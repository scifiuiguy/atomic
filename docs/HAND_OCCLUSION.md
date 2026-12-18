# Hand occlusion: local hands, near-field depth

Normative plan for drawing the user's hands on the Quest while CloudXR streams the volume from the PC. The purpose is to fight hand-tracking latency. Phase **0.7** tasks **7.8** and **7.9** cover the stream itself. This document is the hand-split those tasks use once the compositor is the picture on the wire.

## Purpose

Server-drawn hands arrive late, and a faster PC does not fix that.

On the CloudXR.js path the Quest samples each hand, sends the joints to the PC, and the PC paints them into the stereo picture before encode. The headset then shows that picture. The head pose is small and predicted, and the Quest warps the video for the latest head, so the view stays smooth and the LÖVR mirror on the PC tracks the headset. The finger joints do not get that prediction. They show up as a smooth trail, on the order of a tenth of a second, while the window itself is still at full rate. That trail is the round trip. Encode on a larger GPU shaves milliseconds off a heavy frame. It does not move the joints forward. An EPYC-class CPU is not on this path.

The joints the Quest just sampled are already in the WebXR frame that is about to draw. Drawing the hand meshes there, from those joints, puts the hands on the fingers the user has now. The volume, the glyphs, the splines, and the point cursors stay in the PC picture. A pinch or other event that changes the graph is still a small message to the PC. The hands the user sees are local. The world they see is streamed.

Local hands sit on top of that picture unless something clips them. CloudXR already sends depth and uses it to warp the color mesh. The CloudXR.js session does not return that depth as a texture a hand shader can sample. The Quest's own depth-sensing feature is the real room, so a shader bound to it would clip against furniture. Hand occlusion needs a depth image this app owns, of the streamed scene, for the short range a hand can actually occupy.

## Interaction model this depends on

3OS gives each hand a point cursor that sits about **6 in (0.15 m)** forward of the hand. The user aims with the cursor, so the hand mesh usually stays on the near side of the thing it is selecting. The near field is empty on those frames, and the hands draw in full.

The exception is a reach into a cluster: the cursor is on a node in the back, and the hands pass through the nodes in front. Those frames need a per-texel depth test so the front nodes hide the fingers that have gone through them, while the rest of the hand stays visible. A single distance for the whole hand cannot do that.

## Split

| Drawn on the PC, inside the CloudXR color frame | Drawn on the Quest, after the color frame |
| --- | --- |
| Volume, glyphs, splines, cluster chrome, point cursors | Both hand meshes, from this frame's WebXR joints |
| Near-field depth of that same scene, as its own packet | Clip test of those meshes against the depth packet |

The color frame is the final stereo composite of the world. It has no hand meshes in it. The Quest draws the hands in the same XR frame, immediately after CloudXR's `render()` into the WebXR layer.

## Near-field depth

The map exists so a local hand can go behind streamed geometry. It covers only the space a hand can reach.

### What is rendered

- **Cull.** A node or other surface is included when its bounds intersect a sphere of radius **2.5 ft (0.76 m)** around the head. A large surface whose center is farther still counts when its near face enters that sphere. Surfaces entirely outside the sphere are behind arm's reach and cannot sit between the eye and a hand.
- **Views.** One depth image per eye, using the same eye pose and projection as the color frame with the same frame id. Stereo parallax at arm's length is large enough that one shared map would miss the silhouette.
- **Values.** Eye-linear depth, 16-bit, in meters. Clear is "no occluder." A fragment that hits geometry stores the distance from that eye to the hit.
- **Size.** **128×128** per eye is the floor. **256×256** per eye is the target. That is enough for a finger against a node. The CloudXR reprojection grid is a coarser mesh and is not this map.
- **Empty frames.** When the pass writes no hits, the packet is a one-byte empty. The Quest skips the clip test and draws both hands in full. That is the common case, because the cursor sits forward of the hand.
- **Pass.** Depth-only. Read the small targets back asynchronously and attach them to the color frame they were rendered with. The readback waits on that copy. It does not stall the color encode.

### How it travels

The depth packet is its own message, beside the CloudXR media stream, tagged with the color frame's id. A lossy video frame smears depth, so this map does not ride inside the encoded stereo picture. CloudXR's internal reprojection depth stays inside the SDK.

An empty tag and a pair of images are the only two payloads. Images are raw 16-bit depth, one per eye, plus the eye poses and projections used to render them so the Quest can warp them.

### Clip on the Quest

Warp the depth images by the same head delta applied to that color frame, so the clip edge sits on the silhouette in the video. Then, for each hand fragment:

- Sample the eye's depth image at the fragment.
- A clear sample leaves the fragment visible.
- A stored depth that is closer than the fragment, minus a **3 mm** bias, discards the fragment.

The bias keeps the hand from flickering on the surface it is touching. The test is per fragment, so a wrist in front of a node stays drawn while the fingers inside that node disappear.

The depth belongs to the picture on screen, which is the PC scene at the time that frame was rendered. The hands are current. Clipping current fingers against that picture is the match the user can see. Predicting the occluders forward to "now" would pull the clip edge off the streamed silhouette.

## What this leaves late on purpose

The volume, the cursors, and the result of a pinch still take the stream's round trip. The user sees hands on their fingers immediately, and sees the world, including a cursor about 6 in ahead, update with the video. Selection of a back node while the hands occupy the front nodes is the case the depth map is for. It is not a second, low-latency copy of the volume.

## Acceptance

- With the near field empty, both hands follow the user's fingers, the depth packet is the empty tag, and no server-drawn hand joints appear in the video.
- Moving only the head keeps the hands stuck to the fingers and keeps any clip edge stuck to the streamed silhouette.
- Reaching through a front node so the cursor lands on a node behind it hides the hand fragments that are inside the front node and leaves the fragments closer than that node visible.
- A surface farther than 2.5 ft from the head never clips a hand.
- The color encoder is not blocked on the depth readback.

## Out of scope

- Using CloudXR's reprojection depth, or the Quest room-depth API, as this map.
- Putting hand meshes back into the PC color frame.
- Changing pinch-to-graph latency. That message still goes to the PC.
- Treating a GPU or CPU upgrade as the fix for the joint trail. Those upgrades add frame budget for the volume and the encoder.
