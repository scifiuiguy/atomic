# Build

Atomic uses a **Cargo workspace** for Rust tools and crates, plus **CMake** for the C++ runtime that will link **3OS** starting in Phase 0.7.

## Prerequisites

| Tool | Notes |
|------|--------|
| **Rust (stable)** | `rust-toolchain.toml` pins the channel; install via [rustup](https://rustup.rs). |
| **CMake ≥ 3.20** | Required on **Windows** for the C++ version library and tests. |
| **MSVC 2022** | Visual Studio Build Tools on the RTX 3070 dev box; GitHub Actions uses `windows-latest`. |

Linux CI **builds forma**, runs **glyph + devlog smoke**, and **`cargo test`**.

### forma (GPL — subprocess only)

```powershell
git submodule update --init tools/forma
cargo build --release -p forma-cli --manifest-path tools/forma/Cargo.toml
$env:FORMA_BIN = Join-Path $PWD.Path "tools\forma\target\release\forma.exe"
```

Atomic MIT crates **never link** forma; see [`NOTICE`](../NOTICE).

### Phase 0.1 tools

```powershell
$env:ATOMIC_REPO_ROOT = $PWD.Path
cargo build --release -p atomic-glyph -p atomic-mcp -p devlog-viewer
cargo run -p atomic-glyph --release -- batch --manifest devlog/samples/glyph_manifest.json
cargo run -p devlog-viewer --release
```

### Phase 0.2 graph files

```powershell
cargo build --release -p atomic-cli
cargo run -p atomic-cli --release -- validate --project devlog/samples/example.3vplproj
cargo run -p atomic-cli --release -- init --dir ./mygraph
cargo run -p atomic-cli --release -- init --dir devlog/samples --devlog-example
```

Schemas: [`schemas/3vpl.schema.json`](../schemas/3vpl.schema.json), [`schemas/3vplproj.schema.json`](../schemas/3vplproj.schema.json).

### Phase 0.3 IR and transpile

```powershell
cargo build --release -p atomic-cli
cargo run -p atomic-cli --release -- init --dir devlog/samples --ir-smoke-example
cargo run -p atomic-cli --release -- lower devlog/samples/ir_smoke.3vpl --write
cargo run -p atomic-cli --release -- transpile devlog/samples/ir_smoke.3vplproj --target stub_py
```

IR contract: [`docs/IR.md`](IR.md). Agents edit node `ir` JSON; `lower` refreshes `port_manifest` and `edges`.

## Quick start (Windows)

```powershell
cd C:\path\to\atomic
cargo test --workspace
cmake -S . -B build
cmake --build build --config Release -j
ctest --test-dir build -C Release
```

## Layout (reserved)

| Path | Purpose |
|------|---------|
| `crates/` | `atomic-version`, `atomic-glyphs`, `atomic-graph`, `atomic-glyph`, `atomic-cli`, `atomic-mcp`, `devlog-viewer` |
| `include/`, `src/` | C++ editor / 3OS embedding |
| `cmake/` | Future extras (3OS fetch, install rules) |
| `third_party/3OS` | Git submodule — documented in `COMPAT.md`; **not built** until Phase 0.7 |
| `tools/forma/` | forma checkout (Phase 0.1) |
| `docker/` | Volume-manager image (Phase 0.6). Runbook: [`docs/dev/WSL2_DOCKER.md`](dev/WSL2_DOCKER.md) |
| `schemas/` | `.3vpl` / IR JSON schemas (Phase 0.2+) |
| `devlog/` | Capture scenes; large exports under `devlog/out/` (gitignored) |

## Version string

- Repo root `VERSION` is the semver source of truth.
- Rust: `atomic_version::version()` in crate `atomic-version`.
- C++: `atomic_version()` in `include/atomic/version.h`.

Keep `Cargo.toml` `[workspace.package].version` aligned when bumping releases.