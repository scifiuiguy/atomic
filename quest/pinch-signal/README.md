# Quest pinch signal

The control-socket pinch is already confirmed from the XR simulator. On-device hand pose is the Phase 0.7 CloudXR client (task 7.9).

Empty Unity scene. A controller trigger sends `{"op":"pinch"}` to the editor control port. The wgpu window flashes and the PC plays a beep.

1. Create an empty Unity project with the OpenXR plugin and a Quest build target.
2. Add `PinchSignal.cs` to any GameObject.
3. Set `host` to this PC's LAN address and leave `port` at `9876`.
4. Build and sideload. Pull the trigger.

The container publishes `9876`. From the headset, that is the Windows machine's address on the same network, not `127.0.0.1`.

The CloudXR LÖVR sample sends the same line when the right thumb and index finger pinch. `editor_pinch.lua` is loaded next to `audio_manager.lua` in that sample. From the sample process the editor is `127.0.0.1:9876`.
