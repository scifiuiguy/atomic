# blender_smoke manual gate (Phase 0.4)

Validates **`python_bpy`** on **Blender 4.3** with ping-pong uniform scale.

## Prerequisites

- Blender **4.3**
- Default scene with a **Cube** (or edit `_DEFAULT_OBJECT` in transpiled output / catalog helpers)

## Steps

1. From repo root:

   ```bash
   cargo run -p atomic-cli --release -- validate --project devlog/samples/blender_smoke.3vplproj
   cargo run -p atomic-cli --release -- transpile devlog/samples/blender_smoke.3vplproj --target python_bpy --out-dir build/blender_out
   ```

2. Install add-on: **Edit → Preferences → Add-ons → Install** → select folder `tools/blender_atomic` (or zip `__init__.py`).

3. Enable **Atomic Host (Phase 0.4)**.

4. In the 3D View sidebar (**Atomic** tab), set **Behavior script** to `build/blender_out/blender_smoke_behavior.py`, click **Load & Run**.

5. **Play animation** or let timers run — the Cube should **pulse** in uniform scale with alternating sign (no runaway growth). Console shows `[atomic] ping-pong tick`.

6. Optional: inspect custom props on the Cube — `atomic_ping_pong_sign`, `atomic_ping_pong_interval_s`.

## Pass criteria

- No exceptions in Blender system console.
- Visible scale oscillation on the bound object.
- Log line each tick.

Tag **`v0.4.0`** after this passes on `main`.