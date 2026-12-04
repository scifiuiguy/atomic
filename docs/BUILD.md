# Build

Atomic uses a **Cargo workspace** for Rust tools and crates, plus **CMake** for the C++ runtime that will link **3OS** starting in Phase 0.7.

## Prerequisites

| Tool | Notes |
|------|--------|
| **Rust (stable)** | `rust-toolchain.toml` pins the channel; install via [rustup](https://rustup.rs). |
| **CMake ≥ 3.20** | Required on **Windows** for the C++ version library and tests. |
| **MSVC 2022** | Visual Studio Build Tools on the RTX 3070 dev box; GitHub Actions uses `windows-latest`. |

Linux CI runs **`cargo check` / `cargo test`** only until Phase 0.6 (Docker image).

## Quick start (Windows)

```powershell
cd f:\Atomic
cargo test --workspace
cmake -S . -B build
cmake --build build --config Release -j
ctest --test-dir build -C Release
```

## Layout (reserved)

| Path | Purpose |
|------|---------|
| `crates/` | Rust workspace members (`atomic-version`, later `atomic-glyph`, `atomic-mcp`, …) |
| `include/`, `src/` | C++ editor / 3OS embedding |
| `cmake/` | Future extras (3OS fetch, install rules) |
| `third_party/3OS` | Git submodule — documented in `COMPAT.md`; **not built** until Phase 0.7 |
| `tools/forma/` | forma checkout (Phase 0.1) |
| `docker/` | Volume-manager image (Phase 0.6) |
| `schemas/` | `.3vpl` / IR JSON schemas (Phase 0.2+) |
| `devlog/` | Capture scenes; large exports under `devlog/out/` (gitignored) |

## Version string

- Repo root `VERSION` is the semver source of truth.
- Rust: `atomic_version::version()` in crate `atomic-version`.
- C++: `atomic_version()` in `include/atomic/version.h`.

Keep `Cargo.toml` `[workspace.package].version` aligned when bumping releases.