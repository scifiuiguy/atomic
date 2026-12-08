# Spatial clusters and auto-layout

Normative contract for how **folder-scoped class groups** appear in 3OS space, how **cluster input/output nodes** route splines, and how **in-cluster layout** reduces clutter. Phase **0.2** allows per-node `layout_hint` only; cluster IO, solvers, and 3OS integration land in **0.5+**.

Related: [`NODE_VISUAL_MODEL.md`](NODE_VISUAL_MODEL.md) (hull, halos, splines), [3OS](https://github.com/scifiuiguy/3OS) (telekinesis, voodoo volumes, spatial containers in the **OpenXR** sense).

## What a cluster is

A **cluster** is the **3D graph view of one solution folder**: class source files in that directory map to **one hull per class on disk** — at most **one `.3vpl` node per class file**, never duplicate nodes for the same class in the same folder graph.

| Layer | Rule |
|-------|------|
| **On disk** | One node per class; **`symbol_id`** / file identity; wiring via `port_manifest` and `edges[]`. |
| **In RAM** | **Many runtime instances** per class allowed; **multiplicity** (live instance count) in metadata (schema TBD). **Parking lot:** drill-down to list runtime instance ids; stack/heap visualization in later milestones. |
| **In the field** | One **hull** per class node represents all live instances of that class at cluster LOD. |

Clusters are **not** wrapped in Atomic-owned encapsulation geometry (no cluster cylinder mesh). Layout tends toward a **loose vertical stack** (“school of fish”). **3OS** derives bounds from **voodoo volume** / procedural bbox for selection and focus.

**3OS filesystem UI** (folder matrix in the OS field) is separate from Atomic’s cluster view — analogous to IDE solution explorer vs File Explorer. **Double-pinch** a `.3vpl` / launch via avatar → Atomic renders that folder’s cluster. **MCP** must support **bulk cluster launch** (planned).

## Cluster input / output nodes

Four **color-coded spheres** float with the cluster — **no rings, no cap mesh**:

```text
     [ external cluster input ]   [ internal cluster input ]
              (top left)                  (top right)

           ·  ·  class hulls  ·  ·   (floating, Y-stratified)

     [ external cluster output ]  [ internal cluster output ]
             (bottom left)                (bottom right)
```

| Node | Role |
|------|------|
| **Top left — external cluster input** | All **data + exec** entering from **other clusters** |
| **Bottom left — external cluster output** | All **data + exec** leaving to **other clusters** |
| **Top right — internal cluster input** | Feedback re-entering **this** cluster (after internal output) |
| **Bottom right — internal cluster output** | Feedback leaving toward **this** cluster’s internal input |

Each sphere accepts **both** data and execution splines. **Do not** sum throughput into one mega-thickness at these nodes — **per-thread** typed widths **overlap** visually where splines consolidate (see [`NODE_VISUAL_MODEL.md`](NODE_VISUAL_MODEL.md)).

**There are no direct splines between clusters** that bypass IO nodes. There is also **no** simplified “single trunk” link between cluster pairs at macro view — always **full per-thread splines**, routed through the appropriate external IO nodes.

## Spline routing rules

### Inside a cluster

1. **Downward only** between class hulls: splines travel from **top** ports toward **lower** destinations (aligned with hull top-in / bottom-out).
2. **No loop** on one hull: never route from the **bottom** of a class node straight back into its **top**. Same-class or cyclic calls use **internal cluster output (bottom right) → internal cluster input (top right)**.
3. **External namespace** traffic uses **external** IO only: enter **top left**, leave **bottom left**.
4. **Path geometry:** prefer the cluster **center spine** (vertical lane between IO nodes and hulls). If a hull blocks the spine, **detour around** that hull toward the **destination halo**, not through other hull volumes.

### Across clusters

- Every cross-folder edge is logically **external out (source, bottom left) → external in (target, top left)**.
- When **two clusters** share a viewport, **hover** near a cluster IO node or along a spline → **highlight** the continuation in the **other** cluster (incoming/outgoing segment). No requirement for a visible Bézier skipping IO nodes.
- If the peer cluster is **not** in the field, the remote segment is **not drawn** until revealed.

### Feedback highlight

Only threads using the **internal** IO pair show a **simultaneous** highlight on **bottom right and top right** within the **same** cluster when tracing feedback.

## Vertical stratification (micro layout)

Within a cluster, assign each **class hull** a **Y tier** from **active threads only** — intra-cluster `edges[]` between nodes in that cluster. Unwired `port_manifest` entries do **not** affect Y.

| Metric | Definition |
|--------|------------|
| **Inputs (in)** | **Data + exec** edges from **cluster siblings** into this node’s **top** ports. |
| **Outputs (out)** | Edges to **siblings** from **bottom** ports (and exec out). |

**Flow score** `s = outputs_in - inputs_in` → higher **Y** for output-heavy nodes, lower **Y** for input-heavy, balanced in the middle; ties share Y and separate on **X/Z**.

Cross-cluster edges attach only at **external IO**; they do **not** affect in-cluster Y.

## Horizontal placement and crossing minimization

After Y bands, optimize **(x, z)** (optional small **y** jitter) to minimize **3D spline crossings** among **intra-cluster** threads (exec weighted lower). Use smooth surrogates + **gradient / iterative descent** (no ML required). Sample **azimuth** projections optionally so clutter is not hidden from one view.

**Debounced** reruns after edit bursts inside the folder; not every frame.

## Two layout tiers

| Tier | Scope | Behavior | User control |
|------|--------|----------|--------------|
| **Macro** | Cluster vs 3OS field | **3OS** matrix / collision placement for **where** each cluster volume sits; splines only via IO nodes | **Free drag** (telekinesis), pin, arrange like IDE panes |
| **Micro** | Class hulls inside one cluster | Y from net flow + crossing optimizer; spine-first spline routes | **Automated** on agent/user edits in that folder |

No macro **obstacle-avoidance** around imaginary cluster cylinders — geometry does not exist.

## Cluster manipulation (billboard)

When the user moves a cluster (3OS **telekinesis**), the **whole unit** moves: four IO spheres + all class hulls.

- **Position:** free in 3D.
- **Rotation:** **lock X and Z**; **yaw billboards to face the viewer** on manipulation / cluster change.
- **Atomic** exposes an encapsulated **look-at / billboard** hook the **3OS SDK** calls; clusters do **not** rotate to face each other.

## Focus, hover, and Reveal Reference (normative)

**Split responsibility:**

| Owner | Responsibility |
|-------|----------------|
| **Atomic** | Renders clusters inside **OpenXR spatial containers**; hull/interior LOD zoom; spline + IO geometry; registers **one focus anchor** per cluster for 3OS. |
| **3OS** | Near/far field sync via **voodoo volumes**; cursor hover events into Atomic when near-field; filesystem launch; multi-cluster field layout. |

**Hover:** highlight spline thread and matching segment at peer **external** IO when that cluster is visible.

**Selection** on an external-bound spline → **3OS multi-choice** UI including **Reveal Reference** → launch/focus the cluster containing the spline’s **destination** (and symmetric behavior from entry toward source). MCP/agent paths align with bulk launch.

## Progressive disclosure

No separate “resting trunk” simplification. Disclosure is via **field membership** (peer not drawn), **hover highlight**, and **Reveal Reference** — not aggregated inter-cluster links.

## Throughput and IO overlap

Per-edge **`throughput_units`** (typed width) and **`project_max_throughput`** at load apply along the full path including segments at IO nodes. Threads **overlap** at consolidation spheres; do **not** aggregate bandwidth into a single thicker port shell.

## Agent workflow

1. Classes live in a **folder** → one cluster graph (`cluster_id` / directory URI when schema lands).
2. Edits inside folder → debounced **micro layout** job.
3. MCP (planned): `assign_cluster`, `layout_cluster`, `pin_node_layout`, bulk cluster open.

## On-disk (evolution)

| Field | Purpose |
|-------|---------|
| `cluster_id` / `clusters[]` | Folder binding |
| **One node per class file** | Canonical; multiplicity metadata for RAM count |
| `layout_hint.position` | Hull position after solver |
| `layout_pin` / `layout_generation` | User locks; solver stamp |

0.2.0 samples may predate **multiplicity** fields; validation stays permissive on unknown metadata.

## Phase mapping

| Phase | Deliverable |
|-------|-------------|
| **0.5** | IO node gizmo, downward routing rules, flow-tier Y, spine routing, billboard hook sketch |
| **0.5+** | Crossing optimizer, hover/Reveal Reference, focus anchor registration |
| **0.6+** | Quest graph preview; MCP bulk cluster launch |

## Related docs

- [`NODE_VISUAL_MODEL.md`](NODE_VISUAL_MODEL.md) — hull, cluster IO cross-ref, interior LOD
- [`IMPLEMENTATION_PLAN.md`](../IMPLEMENTATION_PLAN.md) — parking lot (multiplicity drill-down, etc.)
- [`README.md`](../README.md) — agents, clusters, 3OS