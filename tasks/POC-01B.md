# POC-01B - Dual-monitor topology and overlay migration

Execute only after ENV-01 and POC-01A are accepted. Read architecture,
UI/UX and acceptance docs. Use benign test windows; do not use game
memory or inject into games.

## Goals

- Identify actual primary HD and secondary 2K using stable display
  identities, not hardcoded left/right coordinates.
- Test per-monitor DPI and coordinate conversion.
- Test visible fullscreen/borderless occupancy per display,
  distinguishing it from ordinary maximize.
- Test one logical Orb/Island/Hub host migration; no duplicates.
- Test Dock visibility per monitor and safe recovery on hotplug, sleep
  and resume.

## Work

1.  Build a small topology diagnostic with monitor ID, bounds, work
    area, primary flag, DPI and refresh.
2.  Test normal desktop, ordinary maximized window, borderless
    fullscreen test window, fullscreen video test window, both screens
    occupied and one screen disconnected.
3.  Verify mouse/focus movement alone does not cause host oscillation.
4.  Hide overlay on occupied display immediately; show on eligible
    destination only after stable topology/occupancy state.
5.  Test migration animation only after correct hide/show and no focus
    steal are proven.
6.  Simulate repeated state transitions and monitor hotplug; release
    stale HWND/resources.

## Exit

Create `docs/POC-01B-REPORT.md`, include actual topology, manual test
evidence, failure cases and recommended state thresholds. Do not claim
real-game compatibility from a benign window test.
