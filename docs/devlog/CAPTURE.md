# Devlog captures (Phase 0.1)

Outputs go to **`devlog/out/`** (gitignored). CI uploads them as workflow artifacts.

**One command (Windows):** from repo root, run `devlog\capture-devlog.bat` (optional env `FFMPEG` if `ffmpeg` is not on `PATH`).

## Prerequisites

- Built **forma** CLI (`tools/forma/target/release/forma`)
- Built **atomic-glyph** + **devlog-viewer**
- **ffmpeg** on `PATH`, or set **`FFMPEG`** to the full path of `ffmpeg.exe`

## Generate glyphs

```powershell
cd C:\path\to\atomic   # your clone
$env:ATOMIC_REPO_ROOT = $PWD.Path
$env:FORMA_BIN = Join-Path $PWD.Path "tools\forma\target\release\forma.exe"
cargo run -p atomic-glyph --release -- batch --manifest devlog/samples/glyph_manifest.json
```

| Output | What it shows |
|--------|----------------|
| `hero.png` / `hero.gif` | **Class icons only** (10 hero `symbol_id`s) — no `hull_v1`; larger default zoom |
| `spec_cluster.png` | **Instances** — hero archetype cores inside `hull_v1`, halos + port domes; **no static splines** (`--project example.3vplproj`) |

Hero icons use **name-tied archetypes** (wheel→torus, viewport→slab, …), not identical hash primitives.

## Hero still + orbit GIF (class icon grid)

Regenerate glyphs after script changes (cache key includes `class-icon-archetype-v2`):

```powershell
cargo run -p atomic-glyph --release -- batch --manifest devlog/samples/glyph_manifest.json
cargo run -p devlog-viewer --release
```

## Spec cluster still (`hull_v1` + halos + splines)

```powershell
cargo run -p devlog-viewer --release -- --project devlog/samples/example.3vplproj
```

Writes `devlog/out/spec_cluster.png` (+ optional `spec_cluster.gif` when `ffmpeg` is available). GIF: fixed camera; each instance **origami core** spins on its exec axis; halos and ports stay fixed.

If `ffmpeg` is not on `PATH`:

```powershell
$env:FFMPEG = "C:\path\to\ffmpeg\bin\ffmpeg.exe"
cargo run -p devlog-viewer --release
# or: cargo run -p devlog-viewer --release -- --ffmpeg $env:FFMPEG
```

Produces (camera auto-fits the cluster; default `--zoom 1.35` favors readable facet detail):

| File | Use |
|------|-----|
| `devlog/out/hero.png` | Social still / README candidate |
| `devlog/out/hero.gif` | Short orbit loop (≤15 MB — tune `-frames` / scale in devlog-viewer if needed) |
| `devlog/out/frames/` | PNG sequence |

Tighter still: add `--zoom 1.8` (or higher). Wider overview: `--zoom 1.0`.

## Composition notes

- **Cluster:** hero-tier class symbols from `glyph_manifest.json` (5×2 grid).
- **Lighting:** simple directional shade in software renderer; dark blue-grey backdrop.
- **Materials:** forma script uses `alpha≈0.5`, `double_sided=true`; `.3glyph` carries `THREEOS_glyph` tint hints.

## Quest (tier 1)

Deferred past v0.1.0 — see [`QUEST_TESTING.md`](../QUEST_TESTING.md).