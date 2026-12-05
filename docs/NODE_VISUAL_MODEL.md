# Node visual model: class glyph + instance housing

Normative product contract for how **class types** and **class instances** appear in the Atomic graph, how **ports** attach without relying on per-class mesh topology, and how **focus LOD** enables IDE-style graph navigation. Phase **0.2** encodes the stable ids and topology in `.3vpl`; Phase **0.5+** implements rendering and 3OS picking.

## Design constraints

| Constraint | Implication |
|------------|-------------|
| Each **class** can have a **unique origami shape** (forma-backed) | Ports cannot be mounted on a shared “equator” or other fixed mesh feature. |
| Graphs may need **many inputs/outputs** per instance | Housing must scale in port count without redesigning the class glyph. |
| IO direction is **semantic**, not camera-relative | **Inputs on top**, **outputs on bottom** — not front/back. |

## Two visual layers

### Class (type) — origami core

- Identified by `symbol_id` and cached mesh via `glyph_ref` (Phase 0.1 pipeline).
- Semi-transparent, faceted **origami** silhouette — legible at cluster scale.
- **Does not carry** per-instance wiring geometry; shape may differ drastically between classes.

### Instance — open cylinder housing

An **instance** of a class is visually distinct from the bare type: the origami core sits inside a shared **instance frame**:

- **No sidewalls** (open cylinder) so splines and remote previews stay visible.
- **Top pole** — all **inputs** (properties, methods, execution).
- **Bottom pole** — all **outputs** (mirror of top).
- **Center** — class origami glyph floats like a **power core**, anchored along the cylinder axis.

The housing rig is **shared chrome** (procedural or templated mesh); only the core swaps per `glyph_ref`.

## Halo layout (top and bottom)

Each pole has **two concentric halos** plus a **center exec hub**:

| Element | Top (inputs) | Bottom (outputs) |
|---------|----------------|------------------|
| **Outer ring** | Property inputs | Property outputs |
| **Inner ring** | Method inputs | Method outputs |
| **Center** | Execution flow **in** | Execution flow **out** |

**Concentric rings** share the same axis but use a **small vertical offset** so both rings read clearly in an **orthogonal side profile** (not collapsed into one line).

Port positions on a ring are **evenly distributed** by stable order in `port_manifest` — not inferred from origami UVs.

```text
              [ exec in ]
         ○○○○  method in  (inner)
        ○○○○○○  prop in     (outer)
        · · · · ·  (open — no wall)
            [ origami core ]
        ○○○○○○  prop out    (outer)
         ○○○○  method out  (inner)
             [ exec out ]
```

### Logical port kinds

| Kind | Typical role | Default pole |
|------|----------------|----------------|
| `property` | Stateful field get/set | Top = in, bottom = out |
| `method` | Callable; parameters and returns via data ports; completion via exec | Top = in, bottom = out |
| `exec` | Control / pulse / frame-batched execution | Center hub |

Data edges attach to **ring** ports; **exec** edges attach to **center** hubs (see Phase 0.3+ IR for exec semantics).

Large APIs may use **collapsed port groups** at far LOD (single “+N” bead per ring) that expand to full manifests in focus mode — **port ids stay stable**.

## LOD: cluster vs focus (inner)

### Far / cluster LOD

- Core + halos read as **density, color, and pulse** (especially exec hub).
- Class metadata (names, types) deferred to panel or tooltip — not floating text on the glyph.

### Focus / inner LOD

When the user **focuses** an instance:

1. **Expand** — housing scales so halos separate; ports become volumetric pick targets.
2. **Core section** — origami mesh **clips** with a shader-driven plane (lerp like advancing the camera near clip) until roughly the **front half** is removed, exposing interior structure.
3. **Interior shell** — while focused, draw **backfaces** on the remaining hull so the core reads from **inside** the open cylinder.
4. **Halo overlays** — for each connected port:
   - Render the **edge spline** (color-coded by kind/type).
   - **Superimpose** a compact proxy of the **remote endpoint** (glyph or port marker) on the local halo, aligned with the spline.

### Debugger navigation (endpoint proxies)

Picking a **superimposed remote proxy** changes **graph focus** (not merely selecting a wire):

| Intent | IDE analog | Typical starting port |
|--------|------------|-------------------------|
| Follow data/control **downstream** | Step forward | Output port preview |
| Follow **upstream** | Step backward | Input port preview |
| Enter **callee / nested graph** | Step into | Method exec or method bundle |

Editor maintains a **focus stack** (optional) so Step-Back returns to the prior focused instance.

Focus LOD state is primarily **runtime editor state**; `.3vpl` stores stable `port_id` and edges so navigation survives save/load.

## On-disk contract (Phase 0.2)

Each **node** in `.3vpl` should carry at minimum:

| Field | Purpose |
|-------|---------|
| `symbol_id` | Class / node type identity |
| `glyph_ref` | Content-addressed class origami asset (Phase 0.1 cache) |
| `instance_frame` | Reference or enum for shared housing rig version |
| `port_manifest` | Ordered ports: `port_id`, `kind`, `pole`, `ring`, `direction`, `type_ref`, optional `member_id` |
| `host_binding` | Link to `.3vplproj` asset context (separate from member ports) |
| `layout_hint` | Cluster position; optional focus expansion defaults |

Each **edge**:

| Field | Purpose |
|-------|---------|
| `from` / `to` | `{ node_id, port_id }` |
| `edge_kind` | `data` \| `exec` |

Ring/pole placement in the renderer is **derived** from `port_manifest` + `instance_frame` — not stored as free-form 3D coordinates per port (coordinates in `layout_hint` are optional overrides for manual tidy).

## Interaction (3OS, Phase 0.5+)

Pick priority when focused:

1. **Endpoint proxy** on halo → debugger jump.
2. **Halo port** → wire edit / inspect.
3. **Origami core** → type metadata / collapse focus.

## Related docs

- [`IMPLEMENTATION_PLAN.md`](../IMPLEMENTATION_PLAN.md) — Phase 0.2 tasks, Phase 0.5 viewer.
- [`AGENT_MCP.md`](AGENT_MCP.md) — agents supply `port_manifest` slices when adding nodes (later tools).
- Phase 0.1 [`devlog/CAPTURE.md`](devlog/CAPTURE.md) — class glyphs only (no housing yet).