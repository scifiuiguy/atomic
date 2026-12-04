# Compatibility pins

Record the **minimum upstream revisions** each Atomic release was validated against.

## v0.0.1 (Phase 0.0)

| Dependency | Pin | Built in this release? |
|------------|-----|------------------------|
| [3OS](https://github.com/scifiuiguy/3OS) | Submodule `third_party/3OS` @ **`main`** (track branch; record SHA when tagging) | No — header/link integration starts Phase **0.7** |
| [forma](https://github.com/wrong-nebula/forma) | — | Phase **0.1** |
| [3OS_Unity](https://github.com/scifiuiguy/3OS_Unity) | — | Quest harness Phase **0.7** |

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