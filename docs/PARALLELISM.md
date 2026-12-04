# Parallelism & concurrency

Project default (see `IMPLEMENTATION_PLAN.md`). Phase 0.0 only documents policy; runtime enforcement lands with the editor in Phase 0.5+.

## Principles

1. **Use concurrency when work is independent** — VM IPC, glyph batch jobs, telemetry encode, and transpile should not serialize unnecessarily.
2. **Frame-batched hot paths** — One graph snapshot handoff and one telemetry batch per displayed frame.
3. **Configurable refresh** — `display_refresh_hz` (default **72** for Quest 2); frame period `T = 1 / hz`. No magic `72` constants in logic.
4. **Serial zones are explicit** — DCC APIs (`bpy`, Unity) mutate **host main thread** only. Graph writers hold locks briefly; readers use immutable snapshots.

## Anti-patterns

- Blocking the volume manager on a single VM while the other is idle-capable.
- Per-node or per-RPC telemetry flush on the render thread.
- Calling host DCC APIs from thread pool workers.
- `atomic-mcp` tool handlers doing layout or glyph batch work inline on the MCP thread (enqueue + pool instead).

## CI (Phase 0.0)

- GitHub Actions **Windows** and **Linux** jobs run **in parallel**.
- `ctest -j` and `cargo test --workspace` use default parallel harnesses where supported.

## Phase-specific detail

Each implementation phase in `IMPLEMENTATION_PLAN.md` includes a **Parallelism & concurrency** panel; update this doc when those panels introduce new cross-cutting rules.