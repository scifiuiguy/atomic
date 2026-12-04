# Legacy Unity prototype map

The `legacy/` tree is the **pre-reboot Unity VPL experiment**. It is not built by Atomic CI. This page maps familiar prefabs to terms in the new spec (`README.md` / `IMPLEMENTATION_PLAN.md`).

## Node archetypes (`legacy/Assets/Atomic/Prefabs/Creation/`)

| Legacy prefab | New spec concept |
|---------------|------------------|
| `Bool.prefab`, `BoolPrimitive*.prefab`, `BoolSwitches.prefab` | Boolean literal / switch **glyph nodes** |
| `Function.prefab`, `FunctionPrimitive.prefab` | Callable / **function** node |
| `Molecule.prefab`, `MoleculePrimitive.prefab` | Composite / **cluster** of wired nodes |
| `StringPrimitive.prefab` | String literal node |
| `CreationCubes.prefab` | Spatial **layout scaffold** (early cluster grid) |

## Interaction & chrome

| Legacy prefab | New spec concept |
|---------------|------------------|
| `Mode_UI.prefab`, `Mode_UI_01.prefab` | Superseded by **3OS** workspace chrome — not duplicated in Atomic |
| `Input/*QWERTY*` | Desktop/debug input; production uses **3OS control basics** |
| `Transformation/*` | Editor gizmos; production manipulation defers to **3OS** |
| `Cube*HandCollider.prefab` | MRTK-era hand proxies → **3OS pinch / selection** |

## Third-party bulk

`legacy/Assets/Atomic/ThirdParty/MRTK/**` and Oculus samples are **reference only** — not ported. New stack: **3OS** interaction + **forma** glyphs + containerized volume manager.

## Port policy

- **No automatic port** of Unity C# graph runtime to C++/Rust.
- Reuse: visual language ideas, node categories, demo flows when writing `.3vpl` samples.
- Reject: parallel Atomic-specific raycast UI; MRTK coupling.