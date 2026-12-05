# Node visual model: class glyph + instance housing

Normative product contract for how **class types** and **class instances** appear in the Atomic graph, how **ports** attach without relying on per-class mesh topology, and how **focus LOD** enables IDE-style graph navigation. Phase **0.2** encodes stable ids and topology in `.3vpl`; Phase **0.5+** implements rendering and 3OS picking.

## Design constraints

| Constraint | Implication |
|------------|-------------|
| Each **class** can have a **unique origami shape** (forma-backed) | Ports cannot be mounted on a shared “equator” or other fixed mesh feature. |
| Graphs may need **many inputs/outputs** per instance | Housing must scale in port count without redesigning the class glyph; see **parking lot** for collapse when overcrowded. |
| IO direction is **semantic**, not camera-relative | **Inputs on top**, **outputs on bottom** — not front/back. |
| Flow convention | Data and effects **enter from the top** and **exit from the bottom** of an instance (C-style single return on the **outer** bottom ring). |

## Two visual layers

### Class (type) — origami core

- Identified by `symbol_id` and cached mesh via `glyph_ref` (Phase 0.1 pipeline).
- Semi-transparent, faceted **origami** silhouette — legible at cluster scale.
- **Does not carry** per-instance wiring geometry; shape may differ drastically between classes.

### Instance — open cylinder housing

An **instance** of a class is visually distinct from the bare type: the origami core sits inside a shared **instance frame** (`instance_frame`: **`housing_v1`** for Phase 0.2):

- **No sidewalls** (open cylinder) so splines and remote previews stay visible.
- **Top pole** — all **inputs**.
- **Bottom pole** — all **outputs**.
- **Center** — class origami glyph floats like a **power core**, anchored along the cylinder axis.

The housing rig is **shared chrome**; only the core swaps per `glyph_ref`. Halo radius may **grow** when many invocation ports are present (future: collapsed port groups — parking lot).

## Halo layout (top and bottom)

Each pole has **two concentric halos** plus a **center exec hub**:

| Element | Top (inputs) | Bottom (outputs) |
|---------|----------------|------------------|
| **Outer ring** | Property **setter** inputs (and other property **inputs**) | Official **return values** (property getters, method return values) |
| **Inner ring** | **Method invocation** inputs (one port per **call site**, not per method definition) | **Side effects**: callbacks, writes to external references exposed via inputs, non-primary outflows |
| **Center** | Execution flow **in** | Execution flow **out** |

**Concentric rings** share the same axis but use a **small vertical offset** so both rings read clearly in an **orthogonal side profile**.

```text
              [ exec in ]
    ○○○○○  method invoke (inner) — one dot per caller edge
   ○○○○○○○  property setter (outer) — one dot per caller edge
        · · · · ·
            [ origami core ]
   ○○○○○○○  getter / return (outer)
    ○○○○○  side-effect out (inner)
             [ exec out ]
```

If **no caller** wires a method on an instance, the **inner top ring renders no ports** for that method. Two classes calling the **same** method on the same instance ⇒ **two** inner-top invocation ports.

## Ports are per **invocation**, not per member

- **`port_id`** identifies one **invocation** on this instance (unique **within the node**; edges use `{ node_id, port_id }`).
- **`member_id`** names the property or method (e.g. `max_torque`, `applyDamping`).
- Five callers to `Wheel.max_torque` setter ⇒ **five** outer-top property-input ports on the wheel instance, each with its own `port_id`, sharing the same `member_id`.

When halo circumference is exceeded, see **parking lot**: expand/collapse duplicate invocation ports and resize halos (deferred past 0.2; no `collapsed` manifest fields in v0.2.0).

### Property rules

| Operation | Ports |
|-----------|--------|
| **Setter** | **Top outer** input only — **no** bottom output. |
| **Getter** | **Bottom outer** output only (value leaves via bottom); no paired top port for a simple read. |

### Method rules

| Operation | Ports |
|-----------|--------|
| **Invocation** (call from another node) | **Top inner** input — one port per call site. |
| **Primary return** (single return value) | **Bottom outer** output — **paired** 1:1 with the top inner invocation port that has a return. |
| **Callbacks / external refs** touched via that call | **Bottom inner** outputs (side-effect channel), not the outer return ring. |

This keeps **one official return** per invocation on the outer bottom ring (C-style), while still allowing **multiple downstream effects** on the inner bottom ring.

### Execution (center hubs)

- **Exec** edges use **center** top/bottom hubs (frame-batched pulses, Phase 0.3+).
- Ring ports carry **data** and typed side-effect channels unless schema marks otherwise.

### Runtime feedback (Phase 0.5+)

When a **method invocation** runs on an instance:

1. The **origami core glows** (intensity tied to telemetry pulse).
2. A **line renderer** highlights paths from the **top inner** invoke port to each wired **bottom** output for that invocation — **outer** ring (primary return) and/or **inner** ring (side effects), plus **exec** center hubs when wired (one highlight per active port, current frame batch).

Same frame-batching rules as execution MRI (`display_refresh_hz`).

## Validation (Phase 0.2 — `atomic validate`)

Enforce **pole / ring / kind / direction** combinations, including:

| Rule | Requirement |
|------|----------------|
| Property setter | `top` + `outer` + `in`; must not have a paired bottom outer `out` |
| Property getter | `bottom` + `outer` + `out` |
| Method invoke | `top` + `inner` + `in` |
| Method primary return | `bottom` + `outer` + `out`; `paired_port_id` → top inner invoke port |
| Method side effect | `bottom` + `inner` + `out`; linked to invoke via metadata / edge graph |
| Exec | `center` only; `exec` kind; `in` on top hub, `out` on bottom hub |
| Edges | Endpoints exist; `edge_kind` matches port roles; no dangling `port_id` |

## LOD: cluster vs focus (inner)

### Far / cluster LOD

- Core + halos read as **density, color, and pulse** (especially exec hub).
- Class metadata (names, types) deferred to panel or tooltip — not floating text on the glyph.

### Focus / inner LOD

When the user **focuses** an instance:

1. **Expand** — housing scales so halos separate; ports become volumetric pick targets.
2. **Core section** — origami mesh **clips** with a shader-driven plane (lerp like advancing the camera near clip) until roughly the **front half** is removed, exposing interior structure.
3. **Interior shell** — while focused, draw **backfaces** on the remaining hull so the core reads from **inside** the open cylinder.
4. **Halo overlays** — for each connected port: edge spline + **superimposed remote endpoint** proxy on the halo.

### Debugger navigation (endpoint proxies)

Picking a **superimposed remote proxy** changes **graph focus** (Step forward / back / into). Focus stack is editor state; `.3vpl` stores stable `port_id` and edges.

## On-disk contract (Phase 0.2)

### `.3vpl` graph (JSON in v0.2.0; binary reserved in schema, no encoder yet)

| Field | Purpose |
|-------|---------|
| `graph_version` | Format semver aligned with Atomic release (e.g. `0.2.0`) |
| `id` | Graph id |
| `nodes[]` | Instances |
| `edges[]` | Wiring between invocation ports |

**Node:**

| Field | Purpose |
|-------|---------|
| `node_id` | Stable instance id |
| `symbol_id` | Class / type identity |
| `glyph_ref` | `{ cache_key, glb, glyph? }` — Phase 0.1 cache (paths relative to cache root or repo) |
| `instance_frame` | `housing_v1` |
| `port_manifest[]` | Invocation ports (see below) |
| `host_binding` | Optional `{ binding_id }` → `.3vplproj` `target_bindings[]` when node crosses container/host boundary |
| `ir` | Optional empty stub object until Phase 0.3 (`{}` or omitted) |
| `layout_hint` | Optional cluster position |

**`port_manifest` entry:**

| Field | Purpose |
|-------|---------|
| `port_id` | Unique within node |
| `role` | `property_set_in` \| `property_get_out` \| `method_invoke_in` \| `method_return_out` \| `method_side_out` \| `exec_in` \| `exec_out` |
| `pole`, `ring`, `direction` | Redundant but validated against `role` |
| `type_ref` | Built-in enum: `bool` \| `i32` \| `f32` \| `string` \| `object` \| `void` \| `exec` (extensible later) |
| `member_id` | Property or method symbol |
| `paired_port_id` | For `method_return_out` → matching `method_invoke_in` |

**Edge:** `from` / `to` = `{ node_id, port_id }`; `edge_kind`: `data` \| `exec`.

### `.3vplproj` (per graph file on disk)

Frozen from README sketch; **minimal** projects are valid:

```json
{
  "project_version": "1.0",
  "vpl_graph_file": "example.3vpl"
}
```

When any node crosses from the **volume-manager container** to a **host PC / DCC VM**, the proj adds **`target_bindings[]`** (and nodes use optional **`host_binding.binding_id`**) so reopening restores SMB paths, scene paths, `fallback_guid`, `native_subpart_token`, transpile targets, etc. Container-only graphs need only `vpl_graph_file`.

## Tooling (Phase 0.2)

- Crate **`atomic-cli`**, binary **`atomic`**: `validate` (files + **project mode**), `init`.
- Parser: **`serde_json`** only (no simdjson in 0.2).
- **`atomic-mcp`**: `validate_project` — same semantics as project-mode CLI.

## Related docs

- [`IMPLEMENTATION_PLAN.md`](../IMPLEMENTATION_PLAN.md) — Phase 0.2 tasks, parking lot.
- [`AGENT_MCP.md`](AGENT_MCP.md)
- [`devlog/CAPTURE.md`](devlog/CAPTURE.md) — class glyphs only until 0.5 housing render.