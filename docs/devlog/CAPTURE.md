# Devlog captures (Phase 0.1)

Outputs go to **`devlog/out/`** (gitignored). CI uploads them as workflow artifacts.

## Prerequisites

- Built **forma** CLI (`tools/forma/target/release/forma`)
- Built **atomic-glyph** + **devlog-viewer**
- **ffmpeg** on `PATH` (Windows: `F:\ffmpeg\bin\ffmpeg.exe`)

## Generate glyphs

```powershell
$env:FORMA_BIN = "F:\Atomic\tools\forma\target\release\forma.exe"
$env:ATOMIC_REPO_ROOT = "F:\Atomic"
cargo run -p atomic-glyph --release -- batch --manifest devlog/samples/glyph_manifest.json
```

## Hero still + orbit GIF

```powershell
cargo run -p devlog-viewer --release -- --ffmpeg F:\ffmpeg\bin\ffmpeg.exe
```

Produces:

| File | Use |
|------|-----|
| `devlog/out/hero.png` | Social still / README candidate |
| `devlog/out/hero.gif` | Short orbit loop (≤15 MB — tune `-frames` / scale in devlog-viewer if needed) |
| `devlog/out/frames/` | PNG sequence |

## Composition notes

- **Cluster:** hero-tier class symbols from `glyph_manifest.json` (5×2 grid).
- **Lighting:** simple directional shade in software renderer; dark blue-grey backdrop.
- **Materials:** forma script uses `alpha≈0.5`, `double_sided=true`; `.3glyph` carries `THREEOS_glyph` tint hints.

## Quest (tier 1)

Deferred past v0.1.0 — see [`QUEST_TESTING.md`](../QUEST_TESTING.md).