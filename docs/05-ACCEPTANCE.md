# Acceptance and verification v1.2

All tests are PLANNED. No binaries or real-machine POC results exist in
this kit. Test release builds on the actual Windows 11 machine with both
displays connected. Record OS build, CPU/GPU/driver, display
resolutions/DPI/refresh, power mode, test commit and background
baseline. If a scenario is not runnable, mark NOT RUN, never PASS.

## Functional acceptance

| ID  | Scenario                                                    | Pass criterion                                                                                                         |
|-----|-------------------------------------------------------------|------------------------------------------------------------------------------------------------------------------------|
| A01 | Startup with both screens                                   | One Dock each; exactly one visible Orb, Island and Hub on primary; no duplicate instance                               |
| A02 | Launch ordinary apps and launchers                          | Eligible windows centered at common 72%/16:9 inside safe area; no per-app size table                                   |
| A03 | Dock hover maximum + Island alert                           | No clipping or overlap with standardized windows; transparent margins do not steal clicks                              |
| A04 | Manual drag/resize/maximize and popups                      | Manual action respected; popup/dialogs skipped; no resize loop                                                         |
| A05 | Borderless game on HD                                       | Game untouched; HD Dock hides; top group migrates to free 2K; no duplicate                                             |
| A06 | Game remains visible on primary while focus moves secondary | Top group stays on secondary; no oscillation                                                                           |
| A07 | Fullscreen video on 2K; both displays occupied              | Top group follows availability; both occupied -\> all overlays hidden and alerts deferred                              |
| A08 | Hotplug, DPI, resolution, primary change, lock/resume       | No crash, duplicate, stranded overlay or stale HWND                                                                    |
| A09 | Spotify and Brave media alone/together                      | Real supported metadata and controls; unsupported fields/actions omitted                                               |
| A10 | Notification permission granted/denied/revoked              | OS-exposed notifications only; dedupe/privacy; no focus theft; native notification center remains                      |
| A11 | Speaker/Bluetooth Stereo switch                             | Actual default endpoint changes and read-back matches; no success before confirmation                                  |
| A12 | Bluetooth headset off/on; Stereo and Hands-Free endpoints   | Inactive endpoints excluded; Hands-Free not selected as music endpoint without explicit user choice                    |
| A13 | Volume after device switch                                  | UI reads actual target endpoint volume; no unnecessary volume write                                                    |
| A14 | Network, battery, date/time and app mixer                   | Correct real state; unsupported metrics/controls handled honestly                                                      |
| A15 | Dock pins/icons/theme and restart                           | Persistent settings, bounded cache, original app icons unchanged                                                       |
| A16 | Control Orb/Personalization Hub                             | One gear on current host; Settings opens on demand; close/Esc/recovery work                                            |
| A17 | Independent Dock/Island appearance                          | Editing one component leaves the other unchanged; live preview/cancel/apply/reset work                                 |
| A18 | Extreme appearance values and DPI changes                   | Contrast and safe geometry validated; no silent resize of existing windows                                             |
| A19 | Config corruption, fullscreen/hotplug during preview        | Safe defaults and committed config recover; no stale draft or leaked resources                                         |
| A20 | Renderer matrix                                             | Software, Skia software, Skia GPU and FemtoVG variants measured where supported; exact feature set recorded            |
| A21 | HWND topology and input                                     | Compare five independent windows vs grouped host; non-activation, click-through and z-order pass                       |
| A22 | Blur vs tint                                                | Tint fallback clean; blur only enabled if overhang and transparent margins remain visually correct                     |
| A23 | Minimal visual harness                                      | Demo CLI produces requested PNG and JSON; no pixel-diff requirement                                                    |
| A24 | Manual visual interaction                                   | PO verifies focus, hover smoothness, borderless z-order and physical monitor unplug/replug                             |
| A25 | Sparse Package identity                                     | Per-user package registration, ExternalLocation and listener consent verified; no elevated app runtime                 |
| A26 | Audio endpoint classification                               | Active render endpoints identified; Bluetooth Stereo confirmed by PO; default and volume read-back accurate            |
| A27 | Window settling                                             | Window remains stable before layout; one placement attempt; app-managed restore/fixed-size cases logged and not fought |

## POC-01A renderer and window protocol

- Test the same overlay content and same number of surfaces for each
  renderer. Record Slint version, Cargo features, backend, renderer and
  build profile.
- Compare: (1) two Dock HWNDs + separate Orb/Island/Hub HWNDs (five
  overlay HWNDs), (2) two Dock HWNDs + one top host HWND (three overlay
  HWNDs), and each with Settings open on demand.
- Run Idle, maximum Dock hover, expanded Island, Hub expanded,
  notification, and Settings preview. At least 5-minute stable sampling
  per scenario and a 30-minute combined soak.
- Record private resident working set, private bytes, process count,
  HWND count, GPU dedicated/shared memory, CPU, handles and frame
  timing. Do not infer RAM from renderer name.
- Verify software renderer visual features used by the product (scaling,
  transforms, text, transparency) before choosing it. Software rendering
  does not remove all DWM/window failure modes.
- Test Winit style changes and message hooks without replacing the
  WndProc. Confirm the styles survive show/hide and DPI changes.
- Test transparent hit regions with a benign window behind the overlay,
  then manually test over a borderless game. Do not use live game data
  or injection.

## Minimal harness contract

Required debug commands:

``` powershell
AdaptiveDesktop.exe --demo=idle
AdaptiveDesktop.exe --demo=media
AdaptiveDesktop.exe --demo=notification
AdaptiveDesktop.exe --demo=audio-switch
AdaptiveDesktop.exe --demo=dock-hover
AdaptiveDesktop.exe --demo=gaming
AdaptiveDesktop.exe --demo=display-migration
AdaptiveDesktop.exe --demo=settings
AdaptiveDesktop.exe --demo=all --capture-once --report-dir=artifacts
```

The exact executable name may change with the product name. Harness
output: - `screenshots/*.png` only when explicitly requested. -
`reports/windows.json`: HWND, style/ex-style, bounds, monitor ID, DPI,
visibility/cloak, z-order observations. - `reports/runtime.json`:
timestamp, renderer/backend, demo state and build metadata. -
`reports/performance.json`: process tree, private working set, private
bytes, CPU, GPU memory, handles and frame timings. No pixel-diff
framework in the first POC.

## Mandatory manual tests

Screenshots and JSON cannot prove perceived smoothness or correct
interaction. PO must manually test: - Does the overlay steal foreground
focus when clicked? - Does the mouse pass through genuinely transparent
areas? - Does Dock hover feel smooth and avoid clipping? - Does the
overlay stay below/above the correct surface when a borderless game is
running? - Does z-order recover after Alt+Tab and fullscreen
transitions? - Does moving/unplugging/reconnecting the 2K monitor
recover cleanly? - Does audio actually switch to Bluetooth Stereo and
back? Mark each PASS/FAIL/NOT RUN with a short note.

## Resource protocol

- Hard cap: sum of private resident working set for the main app and all
  app-owned helpers \<=100,000,000 bytes (100 decimal MB) at every
  recorded acceptance sample. Target \<=50,000,000 bytes after
  optimization in idle/normal use.
- Record private bytes/commit, private working set, shared working set,
  GPU dedicated/shared memory, CPU, handles and frame timing separately.
  Include Settings open and all overlay windows.
- Use release build without debugger. Record tool and counter definition
  (Task Manager/Process Explorer/PerfMon/ETW). Sample stable scenarios
  at \>=1 Hz for 5 minutes; use a higher-frequency trace for startup,
  hover and migration peaks. Report min/median/p95/max.
- CPU/GPU are monitored and kept reasonable, not hard-capped
  arbitrarily. Idle CPU target \<=0.3% average; sustained unexplained
  idle CPU \>1% for 5 minutes triggers investigation. Hidden/idle
  overlays must not busy-render. GPU acceleration is permitted for
  active smooth animation; report GPU memory and compare game frame
  times to baseline.
- Compare game FPS/frame times with the app disabled and enabled under
  similar conditions. Investigate meaningful regressions, especially 1%
  lows and frametime spikes. Do not claim zero impact without
  measurements.
- Soak at least 2 hours before release with repeated media changes,
  audio switches, launches, hover, host migration and monitor events
  where practical. Investigate sustained memory/handle growth.

## Release gates

Core functional acceptance, supported Windows API gates, recovery,
privacy, visual PO approval, RAM cap and actual release packaging must
be accepted. Optional TFT may be absent. Unit tests and screenshots do
not replace real Windows behavior.
