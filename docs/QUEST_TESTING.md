# Quest 2 testing (pre-CloudXR ladder)

Target HMD: **Meta Quest 2**, default `display_refresh_hz: 72`.

Full tier definitions live in [`IMPLEMENTATION_PLAN.md`](../IMPLEMENTATION_PLAN.md#quest-testing-ladder).

## Tier 0 — Flat devlog (Phase 0.1+)

Desktop PNG/GIF from `devlog/`; no headset required.

## Tier 1 — Glyph gallery APK (Phase 0.1 stretch / 0.5)

_Sideload steps TBD in Phase 0.1._

```text
adb devices
adb push devlog/quest/*.glb /sdcard/Documents/Atomic/glyphs/
# Install atomic-glyph-gallery.apk (artifact TBD)
```

## Tier 2 — Graph preview (Phase 0.5)

`atomic export-quest <project>` → `adb push` bundled JSON + GLBs.

## Tier 3 — Quest pinch signal

Phase 0.7 confirmed the pinch on the editor control socket from the XR simulator: the window flashes and the PC beeps. The first on-device hand confirmation is the CloudXR pose stream (tier 5), also Phase 0.7. Full **3OS_Unity** pinch-select waits until the 3OS build is integrated.

## Tier 4 — Interim host stream (Phase 0.8–0.9, optional)

Air Link / Link / Virtual Desktop / ALVR viewing host compositor — **not** the v1.0 shipping path.

## Tier 5 — CloudXR (Phase 0.7)

Production stream of the volume-manager compositor. On-device hand pose arrives on the media channel. Tiers 1–3 remain regression APKs.

## v0.0.1

No Quest artifacts yet. This file is a stub so ladder work has a single playbook anchor.