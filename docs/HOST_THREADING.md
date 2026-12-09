# Host threading (DCC main thread)

Atomic **transpiles** graphs on any thread; **host mutation** (`bpy`, Unity, …) runs on the DCC **main thread** only.

## Blender (`python_bpy`)

| Concern | Rule |
|---------|------|
| **Codegen** | `atomic transpile … --target python_bpy` is embarrassingly parallel; no `bpy` import in Rust. |
| **Execution** | Generated `*_behavior.py` uses **`bpy.app.timers`** so each tick runs on Blender’s main thread. |
| **Queue** | Phase **0.4** add-on loads behavior scripts and registers timers locally. Phase **0.8** `atomic-agent` will push scripts over IPC and drain the same queue semantics. |
| **Never** | Call `bpy` from worker threads, background asyncio, or Rust pool threads. |

## Generated tick contract

1. `atomic_register_tick()` — unregister any prior timer, register `_atomic_on_tick`.
2. `_atomic_on_tick()` — walk exec chain, resolve data wires into `env`, emit host calls, return `_PING_PONG_INTERVAL` for the next fire.
3. `atomic_unregister_tick()` — clean shutdown.

## Symbols

Host API mapping lives in [`schemas/blender_symbols.json`](../schemas/blender_symbols.json). Custom properties for ping-pong scale (`atomic_ping_pong_sign`, interval) are documented there.

## Manual gate (Blender 4.3)

See [`docs/dev/BLENDER_SMOKE.md`](dev/BLENDER_SMOKE.md).