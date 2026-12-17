# Compatibility pins

Record the **minimum upstream revisions** each Atomic release was validated against.

## v0.6.0 (Phase 0.6)

| Component | Notes |
|-----------|--------|
| Workspace | **0.6.0**; volume-manager image `atomic-volume-manager:0.6` |
| Host | Ubuntu `AtomicUbuntu` on WSL2, virtual disk `F:\WSL\AtomicUbuntu`; Docker Engine inside that distro |
| Viewer | `atomic-editor` via WSLg (`--profile gui`). Adapter: Microsoft Direct3D12 (NVIDIA GeForce RTX 3070 Laptop GPU), `device_type=DiscreteGpu`, Mesa Dozen 26.3.2 |
| 3OS | Stub sidecar only. Submodule pin unchanged until 0.7 |

## v0.5.0 (Phase 0.5)

| Component | Notes |
|-----------|--------|
| Workspace | **0.5.0**; `atomic-layout`, `atomic-editor`, `devlog-viewer` hull captures, `atomic export-quest` |
| MCP | `layout_cluster`, `apply_layout`, `add_node`, `connect_nodes` |
| Quest | Export bundle only; tier-2 Unity APK **not** in gate |
| Desktop | `atomic-editor`: layout positions + pulse tint; spec hulls in `devlog-viewer` |
| 3OS | `third_party/3OS` @ `3ad4e530b2a56e635dd81279c901313e119551b8` (unchanged; link in 0.7) |

## v0.4.0 (Phase 0.4)

| Component | Notes |
|-----------|--------|
| Blender | **4.3+** manual gate (`blender_smoke`); **5.x** validated informally via MCP dev |
| Backends | `python_bpy` tick driver; `schemas/blender_symbols.json`; `tools/blender_atomic` add-on |
| Workspace | **0.4.0**; IR `ir_version` still **0.3.0** on disk |

## v0.3.0 (Phase 0.3)

| Component | Notes |
|-----------|--------|
| IR | Node `ir` JSON (`ir_version` **0.3.0**); `atomic lower` / `transpile`; MCP `transpile_project` |
| `runtime_multiplicity` | Required on nodes for `graph_version` **0.3.x**; one node per `symbol_id` |
| Backends | `universal_ir`, `stub_py`, `python_bpy` (Blender 4.3 gate: `blender_smoke`) |

## v0.2.0 (Phase 0.2)

| Component | Notes |
|-----------|--------|
| `.3vpl` / `.3vplproj` | JSON on disk; `graph_version` **0.2.0**; `atomic validate` / `validate_project` MCP |
| `glyph_ref` | `cache_key` + paths under `.atomic/cache/glyphs/` (Phase 0.1 cache) |

## v0.1.0 (Phase 0.1)

| Dependency | Pin | Built in this release? |
|------------|-----|------------------------|
| [forma](https://github.com/wrong-nebula/forma) | Submodule `tools/forma` @ **`main`** | Yes — `forma` CLI subprocess only (GPL) |
| [3OS](https://github.com/scifiuiguy/3OS) | `third_party/3OS` @ `3ad4e530b2a56e635dd81279c901313e119551b8` (unchanged from 0.0.1) | No |

**forma commit (v0.1.0):** `5cecae80d791c63d0e9524996b51a3183d6f472c` (`main` at submodule add)

## v0.0.1 (Phase 0.0)

| Dependency | Pin | Built in this release? |
|------------|-----|------------------------|
| [3OS](https://github.com/scifiuiguy/3OS) | Submodule `third_party/3OS` @ **`main`** (track branch; record SHA when tagging) | No — header/link integration starts Phase **0.7** |
| [forma](https://github.com/wrong-nebula/forma) | See **v0.1.0** above | — |
| [3OS_Unity](https://github.com/scifiuiguy/3OS_Unity) | — | Quest harness with CloudXR, Phase **1.0** |

### Updating the 3OS submodule

```bash
git submodule update --init third_party/3OS
cd third_party/3OS && git fetch && git checkout origin/main && cd ../..
git rev-parse third_party/3OS
# Paste SHA below when cutting a release:
```

**3OS commit (v0.0.1):** `3ad4e530b2a56e635dd81279c901313e119551b8` (`main` at scaffold)

## Toolchains

| Platform | Rust | CMake / compiler |
|----------|------|------------------|
| Windows (dev + CI) | stable (`rust-toolchain.toml`) | MSVC 2022, CMake ≥ 3.20 |
| Linux (CI) | stable | `cargo` only until 0.6 |