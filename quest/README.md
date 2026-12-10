# Quest graph preview (tier 2)

Unity **greenfield** player for Phase **0.5**: loads `graph_export.json` plus copied GLBs from desktop `atomic export-quest`.

## Export bundle (desktop)

```bash
cargo run -p atomic-cli --release -- export-quest devlog/samples/ir_smoke.3vplproj --out-dir quest/export_sample
```

Produces:

| Path | Purpose |
|------|---------|
| `graph_export.json` | Hull positions, splines, pulse stub |
| `glyphs/<node_id>.glb` | Per-node meshes for instancing |

## Headset drop path

Copy the export folder to the headset:

```text
/Documents/Atomic/graph_export.json
/Documents/Atomic/glyphs/*.glb
```

(`adb push` — see [`docs/QUEST_TESTING.md`](../docs/QUEST_TESTING.md).)

## Unity project (this directory)

1. Unity **6000.x** LTS with **OpenXR** + **Android** build support.
2. Create/open the project rooted at `quest/` when the Unity assets land (Phase 0.5 scaffold — import GLBs, read `graph_export.json`, draw instanced hulls + spline lines).
3. Package id: `com.atomic.graphpreview` → APK name `atomic-graph-preview.apk`.

Pulse animation in-headset mirrors `pulse.active_node_ids` from export until live IPC (0.6+).