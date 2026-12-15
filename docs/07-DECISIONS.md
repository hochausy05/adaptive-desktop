# Decisions and open issues v1.2

## Accepted product decisions

| ADR  | Decision                                                                                        | Rationale                                                         |
|------|-------------------------------------------------------------------------------------------------|-------------------------------------------------------------------|
| D001 | Native Rust Windows 11 companion, not shell replacement                                         | Reversible and resource-bounded                                   |
| D002 | Four surfaces: Dock, Island, System Hub, Control Orb                                            | Separate navigation, activity, status and customization           |
| D003 | Hard RAM ceiling 100 MB; optimization target 50 MB                                              | Bound resource use without sacrificing UI quality                 |
| D004 | Common centered window geometry, initial 72% linear scale and approx. 16:9                      | Consistent workspace and safe area                                |
| D005 | Launchers included; gameplay excluded; respect manual actions and fixed sizes                   | Avoid fighting third-party apps                                   |
| D006 | Primary HD, secondary 2K; per-monitor Dock; one top group migrates together                     | No duplicate top UI                                               |
| D007 | Quick audio switch is core; user’s laptop speakers and Bluetooth headset are separate endpoints | Frequent daily workflow                                           |
| D008 | TFT optional and disabled; no health, advice, MetaTFT or game memory                            | Policy and accuracy uncertainty                                   |
| D009 | Control Orb opens native Personalization Hub                                                    | Single customization entry point                                  |
| D010 | Dock and Island appearance settings are independent                                             | User explicitly requested independent size/color/transparency     |
| D011 | Slint is preferred UI candidate, not final until POC-01A                                        | Avoid hand-writing Settings UI while proving overlay requirements |
| D012 | Prefer one top host HWND + two Dock HWNDs if hit-testing/focus pass                             | Reduce windows and keep top surfaces synchronized                 |
| D013 | Compare five independent HWNDs against grouped host                                             | Measure RAM and reliability, not assumptions                      |
| D014 | Tint fallback by default; blur optional after visual POC                                        | Avoid blurred transparent margins around Dock hover envelope      |
| D015 | Minimal CLI demo/screenshot/JSON harness; no pixel diff in first POC                            | Useful evidence without building a test framework                 |
| D016 | Sparse Package per-user identity is the notification experiment                                 | Keep app binary outside MSIX and avoid admin runtime              |
| D017 | Audio switch isolates undocumented default-endpoint setter and reads back actual state          | Avoid false success and contain compatibility risk                |
| D018 | Window manager uses settling/debounce and one-shot placement                                    | Avoid fighting Electron/CEF/launcher restore logic                |
| D019 | CPU/GPU monitored but not arbitrarily hard-capped; RAM remains strict                           | Preserve visual quality while avoiding waste                      |

## Implementation candidates requiring POC evidence

- Slint version, features and renderer: choose after POC-01A.
- Grouped versus separate overlay HWND topology: choose after POC-01A.
- Winit HWND style/message integration: choose after POC-01A.
- DWM blur versus tint: tint remains default unless POC proves clean
  blur.
- Audio default endpoint switching adapter: isolate and review; do not
  assume undocumented COM is stable.
- Sparse Package manifest/certificate/registration: verify on actual
  Windows build.
- Window settling/debounce timing: initial 150-300 ms proposal, tune
  from actual launcher behavior.
- Actual monitor resolutions/DPI/refresh and audio endpoint IDs: ENV-01.

## Open gates

### POC-01A review-fix provisional findings (2026-12-15)

- All four pinned Slint renderer feature configurations compile in Release with one shared D: target. This is build evidence only; no corrected-source GUI renderer was launched.
- Native GDI regions now model visible surfaces and Dock icon overhang, and the subclass callback avoids mutable aliasing across the WndProc call. Runtime hit-testing, foreground preservation and cleanup still require Windows interaction tests.
- The resource sampler now records process identities and separates per-process from aggregate rows, but no new sample has been collected. Earlier short Skia GPU/FemtoVG working-set exceedances remain unresolved evidence.
- Keep renderer, grouped/separate HWND topology, blur and platform-adapter decisions open. No production choice follows from these source/build checks.

| ID  | Question                                                                 | Gate                                                                    |
|-----|--------------------------------------------------------------------------|-------------------------------------------------------------------------|
| O01 | Actual HD/2K resolution, topology, DPI, refresh, OS build                | ENV-01                                                                  |
| O02 | Bluetooth Stereo endpoint ID, active-state behavior and switch read-back | POC-02A                                                                 |
| O03 | Brave/Spotify GSMTC exposure and Windows notification identity/consent   | POC-02B                                                                 |
| O04 | Slint renderer, memory, transparency, click-through, Winit message chain | POC-01A                                                                 |
| O05 | Grouped top host versus separate HWNDs                                   | POC-01A                                                                 |
| O06 | Borderless fullscreen detection, hotplug and migration                   | POC-01B                                                                 |
| O07 | Window settling and fixed-size launcher behavior                         | POC-WINDOW-01                                                           |
| O08 | Actual UI appearance, icon assets, colors and final product name         | UI-01 / PO                                                              |
| O09 | Riot policy permission for TFT live data/capture                         | BLOCKED by default; no OCR/capture until permission is clearly verified |
| O10 | Actual RAM, CPU, GPU memory, game frame-time impact and package behavior | OPT-01 / PACK-01                                                        |

If a Must requirement is infeasible, present evidence and request PO
approval for a fallback. Never bypass OS security or anti-cheat. New
architecture decisions require status, date, alternatives, rationale,
consequences, verification and approval.

## Provisional findings — POC-01A (2026-12-15; not accepted)

- This section is a provisional technical finding only. The earlier
  Software smoke evidence and failed F: matrix record are preserved. A
  subsequent disk audit selected a shared D: target; all four Release
  renderer builds then passed, their copied executables passed SHA-256
  checks, and all four renderer configurations compiled again after the
  latest source fixes. See `docs/POC-01A-REPORT.md` and
  `poc/batch-01/renderer-matrix-results.json`.
- 24 short grouped runtime starts (4 renderers × idle/Dock-hover/all ×
  size/transform) reported the explicitly requested renderer initialized
  without fallback and produced PNG/JSON artifacts. They were five-second
  screening runs; process exit codes were unavailable, and they do not
  constitute visual acceptance or required benchmarks.
- Pure logic and CLI/report tests pass (11 tests). Latest fmt, Clippy and
  default FemtoVG Release build pass. A follow-up source change now
  reapplies overlay styles after hide/show/resize/move, because earlier
  sampled HWND styles lost `WS_EX_NOACTIVATE` after those transitions.
  The reapplication change is compiled but awaits runtime verification.
- Short resource samples exceeded the 100,000,000-byte private-working-set
  ceiling for Skia GPU and FemtoVG. Process attribution and CPU sampling
  need further review; the previous CPU readings are invalid. Do not claim
  resource compliance.
- Dock hover quality, input/focus behavior, actual cross-process
  click-through, separate topology, five-minute scenarios, the 30-minute
  soak and mandatory manual checks remain open. No production renderer,
  topology, blur mode or architecture is selected. POC-01B remains locked.
