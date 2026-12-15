# POC-WINDOW-01 - Window settling and common geometry

Execute after ENV-01 and POC-01B. Read PRD, UI/UX, architecture,
acceptance and POC gates. Do not implement a persistent production
window manager before this POC is reviewed.

## Goals

- Detect newly shown top-level windows.
- Wait until Electron/CEF/launcher restore behavior settles.
- Apply common 72%/approx. 16:9 layout once where allowed.
- Center fixed-size launchers without forcing resize.
- Respect manual user actions and avoid focus theft.

## Work

1.  Use `SetWinEventHook` OUTOFCONTEXT for relevant show/location
    events; maintain a bounded candidate registry and handle reuse.
2.  On SHOW, do not call `SetWindowPos` immediately.
3.  Start a settling timer after the last geometry event (initial
    proposal 150-300 ms). Sample geometry twice; if it changes, restart
    debounce. Bound total wait (initial proposal 1.5 seconds). If not
    stable, skip and log.
4.  Before layout, verify top-level eligibility, `IsWindowVisible`, not
    minimized, `DWMWA_CLOAKED == 0`, non-zero visible frame and known
    monitor/DPI. Cloak state alone is not readiness.
5.  Inspect styles and current constraints. `WS_THICKFRAME` and
    `WS_MAXIMIZEBOX` are hints; custom app behavior may differ.
6.  For resizable ordinary windows, calculate the common 72%/16:9 target
    inside safe area.
7.  For Riot Client, League Client and Delta Force Launcher, attempt
    resize only if current evidence shows it is allowed. If
    refused/reverted or fixed-size, center at nearest legal current
    size; do not hardcode a resolution list.
8.  Use `SWP_NOACTIVATE` where appropriate. Read back geometry after the
    operation.
9.  If the app restores its prior geometry after the attempt, stop. No
    repeated `SetWindowPos` loop.
10. Respect user drag/resize/maximize. Provide an explicit Restore
    Layout action in the eventual product, not automatic repeated
    correction.
11. Log eligibility reason, wait duration, before/after bounds, DPI,
    resize decision, result and fallback.

## Test applications

Brave, Spotify, File Explorer, MetaTFT, VS Code, Riot Client, League
Client and Delta Force Launcher. Do not alter gameplay windows.

## Deliverable

Create `docs/POC-WINDOW-01-REPORT.md` with per-app behavior, screenshots
where useful, geometry logs, fixed-size exceptions and manual tests.
Status TECHNICAL REVIEW PENDING or BLOCKED.
