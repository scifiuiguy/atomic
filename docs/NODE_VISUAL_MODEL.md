# Node visual model: class glyph + instance hull

Normative product contract for how **class types** and **class instances** appear in the Atomic graph, how **ports** attach without relying on per-class mesh topology, and how **multi-level focus LOD** enables IDE-style graph navigation. Phase **0.2** encodes stable ids and topology in `.3vpl`; Phase **0.5+** implements rendering and 3OS picking (splines, collapse, interior harness, nested zoom).

## Design constraints

| Constraint | Implication |
|------------|-------------|
| Each **class** can have a **unique origami shape** (forma-backed) | Ports cannot be mounted on a shared “equator” or other fixed mesh feature. |
| Graphs may need **many inputs/outputs** per instance | Hull halos scale in port count; **invoke collapse** groups call sites on one dome port until expanded (see below). |
| Parameters per invocation can be large | **One external spline per invocation** at cluster LOD; parameters bundle **inside** the hull (harness), not as extra halo ports. |
| IO direction is **semantic**, not camera-relative | **Inputs on top**, **outputs on bottom** — not front/back. |
| Flow convention | Data and effects **enter from the top** and **exit from the bottom** of an instance (C-style single return on the **outer** bottom ring). |
| Cluster scope | **One hull per class file** in a folder graph; many runtime instances in RAM collapse to one node with **multiplicity** metadata (see [`CLUSTER_LAYOUT.md`](CLUSTER_LAYOUT.md)). |

## Cluster input / output nodes

A **cluster** (one solution folder) adds four **IO spheres** above/below the class hulls — not part of any instance `hull_v1`:

| Position | Name |
|----------|------|
| Top left | **External cluster input** |
| Bottom left | **External cluster output** |
| Top right | **Internal cluster input** |
| Bottom right | **Internal cluster output** |

Color-coded spheres only (no cluster rings or encapsulating mesh). **External** pair routes all **cross-folder** data and exec; **internal** pair routes **in-cluster feedback** so splines never run **bottom → top** on the same class hull. Full routing and layout rules: [`CLUSTER_LAYOUT.md`](CLUSTER_LAYOUT.md).

At IO consolidation points, **per-thread** spline thickness (**typed-width throughput**) **overlaps** — bandwidth is not summed into one fat port.

## Two visual layers

### Class (type) — origami core

- Identified by `symbol_id` and cached mesh via `glyph_ref` (Phase 0.1 pipeline).
- Semi-transparent, faceted **origami** silhouette — legible at cluster scale.
- **Does not carry** per-instance wiring geometry; shape may differ drastically between classes.

### Instance — open cylinder hull

An **instance** of a class is visually distinct from the bare type: the origami core sits inside a shared **instance frame** (`instance_frame`: **`hull_v1`** for Phase 0.2):

- **No sidewalls** (open cylinder) so splines and remote previews stay visible.
- **Top pole** — all **inputs**.
- **Bottom pole** — all **outputs**.
- **Center** — class origami glyph floats like a **power core**, anchored along the cylinder axis.

The hull rig is **shared chrome**; only the core swaps per `glyph_ref`. Halo **radius** and port **layout** follow collapse/expand rules below.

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

**Port chrome (external):** each halo attachment point is a **dome-shaped** pick target (not a flat pin). At the invoke halo, **no cross-sectional detail** is required on the dome — bundled parameters are an **interior** concern.

### Invocation collapse and expand (same `member_id`, many call sites)

Editors may **collapse** multiple invocation ports that share the same `member_id` (and ring/role) into one **group** for display. **Stable `port_id`s and edges do not change** — collapse is view state unless persisted later as an optional layout hint.

| Mode | Halo | Splines |
|------|------|---------|
| **Collapsed** | One **dome** on the ring; group represents N invocations | All N caller edges land on that **single** dome (splines may fan inward but share one attachment) |
| **Expanded** | N domes **evenly distributed** around the ring | Each invocation spline connects to **its own** dome |

**Halo sizing (expanded):** radius is the minimum that satisfies **minimum angular padding** between adjacent domes on that ring (and between rings). Collapsed mode uses the smaller footprint of one dome.

Property setters follow the same collapse pattern on the **outer top** ring when many callers wire the same setter.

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

### Data splines and throughput (Phase 0.5+ display)

At **cluster / exterior LOD**, render **one spline per data edge** (per invocation thread), not one spline per parameter.

**Thickness** encodes how much typed data the thread carries:

- Each edge has **`throughput_units`** = sum of **typed widths** for the values on that thread (invoke args, return payload, setter value, side-effect bundle). Widths come from a fixed table by `type_ref` / schema type (e.g. `bool` < `f32` < `string` < `object`; structs sum fields).
- **`project_max_throughput`** = maximum `throughput_units` over **all data edges** in the loaded project graph. **Derived at load** (validate/editor); not required in `.3vplproj` for v0.2.x.
- Rendered thickness: `lerp(min_px, max_px, throughput_units / project_max_throughput)` with `project_max_throughput ≥ 1`. Zero-arg / void-only invocations sit at **min** thickness; the single fattest thread in the project sits at **max**.

No cross-sectional “multi-conductor” detail is drawn on the **external** invoke dome; thickness is the summary.

### Runtime feedback (Phase 0.5+)

When a **method invocation** runs on an instance:

1. The **origami core glows** (intensity tied to telemetry pulse).
2. A **line renderer** highlights paths from the **top inner** invoke port to each wired **bottom** output for that invocation — **outer** ring (primary return) and/or **inner** ring (side effects), plus **exec** center hubs when wired (one highlight per active port, current frame batch). Highlight uses the same thickness rules as idle splines unless telemetry overrides brightness.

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

## LOD stack (exterior → interior)

**Label policy:** instance, class, method, and property **names are hidden by default** at exterior/cluster LOD. When zoomed **inside** a class, method, or property, show the **name at the top** of that interior view (title bar / floating header).

### L0 — Cluster / far

- Core + halos read as **density, color, pulse**, and **spline thickness** (throughput).
- **No floating names** on instances.

### L1 — Instance focus (inside the hull)

When the user **focuses** an instance (cross-section + interior camera):

1. **Expand** — hull scales; halo domes separate when invocation groups are expanded.
2. **Core section** — origami mesh **clips** (shader plane) until roughly the **front half** is removed.
3. **Interior shell** — draw hull **backfaces** so the space reads from inside the open cylinder.
4. **Exterior halo (looking up):** still **domes only** on the ring — not param-level detail on the halo surface.

**Interior invoke fan-in (top of inside view):**

- Above the callee’s interior layout, show the **caller instance** as its real **origami glyph** (the invoking class), not a generic dome on the far side of the halo.
- **Below** that caller glyph: a **smaller param halo** — one **dome per incoming argument** for that invocation.
- Each argument has its **own thin spline** from its dome; splines **merge into a thicker harness** (wire-bundle) that routes to the **method node** inside the class interior.

Setter/property wiring uses the same harness idea where multiple values feed a property (scaled to arity).

**Halo overlays (L1):** optional **superimposed remote endpoint** proxies on exterior domes for debugger jumps; picking navigates focus (below).

### L2 — Class interior layout

Zoomed **inside** the instance’s class (members view):

| Region | Typical placement | Rationale |
|--------|-------------------|-----------|
| **Methods** | **Center** (axis neighborhood) | Param harnesses from top halos route downward into method “nodes” without crossing property lanes |
| **Properties** | **Closer to outer hull** (radial periphery) | Reduces harness **entanglement** with method bundles |

Methods and properties are spatial nodes in this LOD (not yet fully encoded in `.3vpl` layout beyond `layout_hint`; editor owns interior positions).

### L3 — Property focus

Selecting a **property** zooms in:

- **Attributes:** data type, **current assigned value**, optional **stream history** (when telemetry/recording enabled).
- **Value vs reference coloring:** **by-value** (struct/class copy) vs **by-reference** (live object elsewhere) use distinct colors; references are labeled as **synced for convenience** inside this hull while authoritative data lives outside.
- **Navigation:** picking a **referenced** property (or reference-valued field) **exits** this hull and **focuses the referenced instance** — same class of navigation as picking an **invoking caller** glyph.

Primitive properties stop at L3 unless the user drills into bitwise/stream views (future).

### L4 — Method focus

Selecting a **method** zooms into a **method hull** (same pole semantics as instance `hull_v1`, at method scale):

- **Top:** parameter inputs (domes + harness fragments as needed).
- **Bottom:** return values and **reference assignments** flowing out.
- Method **name** at top of this interior only.

### Debugger navigation (endpoint proxies)

Picking a **caller origami**, **reference** property, or **superimposed remote proxy** updates **graph focus** (Step forward / back / into). Focus stack is **editor state**; `.3vpl` stores stable `port_id`, edges, and types — not collapse/zoom level.

## On-disk contract (Phase 0.2)

### `.3vpl` graph (JSON in v0.2.0; binary reserved in schema, no encoder yet)

| Field | Purpose |
|-------|---------|
| `graph_version` | Format semver aligned with Atomic release (e.g. `0.2.0`) |
| `id` | Graph id |
| `nodes[]` | Class nodes (one per class file per folder; runtime multiplicity in metadata — planned) |
| `edges[]` | Wiring between invocation ports |

**Node:**

| Field | Purpose |
|-------|---------|
| `node_id` | Stable class node id in this graph |
| `symbol_id` | Class / type identity |
| `glyph_ref` | `{ cache_key, glb, glyph? }` — Phase 0.1 cache (paths relative to cache root or repo) |
| `instance_frame` | `hull_v1` |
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

**Display-derived (not persisted in 0.2.0):** `project_max_throughput` and per-edge `throughput_units` from typed-width rules at **project load**; optional future fields on edges or IR in 0.3+.

## Tooling (Phase 0.2)

- Crate **`atomic-cli`**, binary **`atomic`**: `validate` (files + **project mode**), `init`.
- Parser: **`serde_json`** only (no simdjson in 0.2).
- **`atomic-mcp`**: `validate_project` — same semantics as project-mode CLI.

## Related docs

- [`CLUSTER_LAYOUT.md`](CLUSTER_LAYOUT.md) — cluster IO nodes, flow-tier Y, crossing solver, 3OS billboard/Reveal Reference.
- [`IMPLEMENTATION_PLAN.md`](../IMPLEMENTATION_PLAN.md) — Phase 0.2 tasks, parking lot.
- [`AGENT_MCP.md`](AGENT_MCP.md)
- [`devlog/CAPTURE.md`](devlog/CAPTURE.md) — class glyphs only until 0.5 hull render.