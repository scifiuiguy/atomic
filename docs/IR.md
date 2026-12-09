# Universal IR (Phase 0.3+)

Compiler IR for Atomic graphs: agents **author and edit IR**; the editor **projects IR → nodes** (ports, edges, glyphs refresh). Authors do not hand-edit `.3vpl` nodes or paste IR JSON in normal workflows.

**Storage (0.3.0):** structured JSON in each node’s **`ir`** field (option **A**). `graph_version` **0.3.0** when IR schema is required for validation. See [`NODE_VISUAL_MODEL.md`](NODE_VISUAL_MODEL.md), [`CLUSTER_LAYOUT.md`](CLUSTER_LAYOUT.md).

## Pipeline

```text
Agent (text/voice/MCP) → mutate node.ir[] 
                       → sync graph (port_manifest, edges) from IR 
                       → optional transpile (per binding targets)
```

**Samples:** `devlog/samples/example.3vpl` stays without hand-authored IR (`{}` or omitted). **`devlog/samples/ir_smoke.3vpl`** + goldens are produced by **`atomic lower` / tests**, not manual IR editing.

## Type system and throughput widths

IR types drive **`type_ref`** on ports and **typed-width `throughput_units`** for spline thickness (table defined here; `project_max` derived at load).

| IR type | Width units (default) | Maps to `type_ref` |
|---------|----------------------|-------------------|
| `bool` | 1 | `bool` |
| `i32` | 4 | `i32` |
| `f32` | 4 | `f32` |
| `string` | 8 | `string` |
| `ref` / `object` | 16 | `object` |
| `void` | 0 | `void` |
| `exec` | 0 | `exec` |

Structs/products sum field widths. Extensible in patch releases.

## Op set (broad 0.3 catalog)

Normative list for `docs/IR.md` evolution; not every op must emit in stub backend.

| Category | Ops (sketch) |
|----------|----------------|
| **Literals** | `const_*`, `unit` |
| **Data** | `copy`, `phi`, `construct`, `field_get`, `field_set` |
| **Control** | `br`, `cond_br`, `loop`, `invoke` (internal), `return` |
| **Graph / members** | `get_property`, `set_property`, `call_method` |
| **Host** | `foreign_call` (see below) |
| **Exec** | `exec_enter`, `exec_exit`, `exec_wire` |
| **Debug** | `source_loc`, `binding_ref` |

Each op carries stable **`op_id`**, optional **`source_loc`** (line map / telemetry), and typed operands.

## `foreign_call` vs graph-native members

Two ways to reach host/DCC APIs from IR:

| Style | Shape | Benefits | Consequences |
|-------|--------|----------|--------------|
| **`foreign_call`** | `{ binding_id, api_symbol, args[], results[] }` | Explicit VM/app boundary; multi-binding graphs emit per-backend without re-lowering IR; matches `target_bindings[]`; easy parallel transpile per binding | Agents must know `binding_id`; less “pretty” for pure in-cluster logic |
| **`member_id` + implicit binding** | Reuse `call_method` / properties with `host_binding` on node | Reads like the spatial graph; smaller IR for single-binding projects | Multi-host graphs need implicit rules (which binding?); transpiler must join node `host_binding` + `member_id` → host API; harder to partition work by VM |

**Authoring (0.3):** **No choice required** — agents may use either style; both are first-class in IR. Transpile always runs **one canonical IR** per graph; emitters normalize `call_method` + `host_binding` → `foreign_call` internally when needed for multi-binding partitions.

**Not in 0.3:** **edge-first lower** (graph `edges[]` → IR). IR is edited first; `port_manifest` / edges **refresh from IR**. `ir_smoke` goldens are built via IR fixtures + sync, not manual edge wiring.

## Project: `language_mode` vs `transpile_target`

| Field | Where | Meaning |
|-------|--------|---------|
| **`language_mode`** | `.3vplproj` | Authoring **dialect** for agents/UI (`universal_ir`, future native palettes). Does **not** pick an executable code generator by itself. |
| **`transpile_target`** | `target_bindings[].application` | Which **backend plugin** emits runnable host code for that **binding** (`python_bpy`, `csharp_unity`, …). |

**Transpile flow (one IR lowering):**

1. Load graph + **canonical IR** in nodes (agent-maintained).
2. **Single** IR validate/normalize pass (including host-op lowering to `foreign_call` where emit requires it).
3. If **no** `target_bindings`: **`universal_ir`** dump / diagnostics only.
4. If **bindings** exist: for each referenced `binding_id`, run that **`transpile_target`** backend **in parallel** on **method subgraphs** (deterministic merge sorted by `method_id` / `op_id`).

Same IR, multiple text emitters—never a separate IR copy per host.

## Crates (0.3)

| Crate | Responsibility |
|-------|----------------|
| **`atomic-ir`** | IR AST, JSON (de)serialize, validate, **typed widths**, graph↔IR sync hooks, **lowering** helpers |
| **`atomic-transpile`** | `TranspileBackend` trait, **registry** (`universal_ir`, `stub_py`, `python_bpy` unimplemented), line maps, **parallel method subgraph** emit |

`atomic-cli`: `lower`, `transpile`; `atomic-mcp`: **`transpile_project`** (and IR-aware validate as needed).

## Parallel lowering

**Unit:** one **method subgraph** (callable region tied to a `call_method` / function body) per worker task.

**Merge:** deterministic ordering by `(node_id, method_id, op_id)` for golden tests.

## Stub backend (gate)

**`stub_py`:** annotated Python-shaped header + comments (not runnable Blender code) and **line map** JSON.

**`python_bpy`:** runnable `*_behavior.py` tick driver (`bpy.app.timers`), exec walk + data wires; symbols in [`schemas/blender_symbols.json`](../schemas/blender_symbols.json). Gate sample: `devlog/samples/blender_smoke.*`.

## Related

- [`IMPLEMENTATION_PLAN.md`](../IMPLEMENTATION_PLAN.md) Phase 0.3–0.4
- [`CLUSTER_LAYOUT.md`](CLUSTER_LAYOUT.md) — layout not in 0.3 scope