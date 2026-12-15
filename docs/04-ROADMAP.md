# Implementation roadmap v1.2

Status: planned, not started. One task at a time. Each task requires
evidence, technical review and PO approval before the next dependent
task. POC results may change implementation details through an accepted
ADR; they do not silently change product scope.

## Batch grouping

The task-to-batch grouping, batch dependencies, scope and acceptance
gates are documented in [`docs/11-BATCH-PLAN.md`](11-BATCH-PLAN.md).
That plan groups the existing roadmap tasks; this roadmap remains the
source of truth for task-level dependencies and exit criteria.

| Task          | Dependencies                                           | Scope                                                                                                                        | Exit gate                                                                             |
|---------------|--------------------------------------------------------|------------------------------------------------------------------------------------------------------------------------------|---------------------------------------------------------------------------------------|
| ENV-01        | none                                                   | Verify Windows/toolchain, Git, real display topology/DPI, audio endpoint identities, smoke build                             | Environment report; no product code or global changes                                 |
| POC-01A       | ENV-01                                                 | Slint renderer matrix; overlay HWND topology; Winit styles/input; click-through; Dock overhang/blur; minimal harness; memory | Comparative report, chosen renderer/topology ADR, no focus/hit-test failure           |
| POC-01B       | ENV-01, POC-01A                                        | HD/2K topology, DPI, fullscreen/borderless occupancy, migration, hotplug                                                     | Real dual-monitor test; one top group; no duplicates or overlays over fullscreen      |
| POC-02A       | ENV-01                                                 | Audio active endpoint enumeration, Bluetooth Stereo/Hands-Free classification, default switch adapter, read-back volume      | Actual speaker/Bluetooth Stereo switch or documented blocker and PO-approved fallback |
| POC-02B       | ENV-01                                                 | GSMTC Spotify/Brave; Sparse Package; notification listener capability/consent; stable ExternalLocation scripts               | Real media evidence; notification access succeeds or graceful limitation documented   |
| POC-WINDOW-01 | ENV-01, POC-01B                                        | Window event settling, geometry stability, common 72% layout, fixed-size launchers                                           | Brave/Spotify/MetaTFT/Riot/League/Delta Force launcher tests; no fight loop           |
| POC-03        | POC-01A, POC-01B                                       | Native taskbar coexistence, exit/recovery, fullscreen behavior                                                               | Native Start/taskbar usable; no shell patch; recovery verified                        |
| UI-01         | POC-01A/B, POC-02A/B, POC-WINDOW-01, POC-03            | Final mockups and interaction design including four surfaces, Personalization Hub and two displays                           | PO approves visual direction, sizes, colors, animations, safe areas and fallbacks     |
| CORE-01       | UI-01                                                  | Cargo skeleton, event reducer, typed config, diagnostics, provider interfaces, safe geometry and tests                       | Release build; schema migration, independent component settings and lifecycle tests   |
| DISPLAY-01    | CORE-01, POC-01B                                       | Stable display identity, DPI, occupancy and shared top-host migration                                                        | State table unit tests and real dual-monitor handoff                                  |
| WINDOW-01     | CORE-01, POC-WINDOW-01                                 | Production window tracker, settling state machine, exclusions and restore shortcut                                           | Supported app set works; fixed-size exceptions logged; manual actions respected       |
| DOCK-01       | DISPLAY-01                                             | Dock pins/running windows, launch/switch/minimize and icon mapping                                                           | Per-monitor Dock and native taskbar fallback                                          |
| DOCK-02       | DOCK-01, POC-01A                                       | Hover magnification, tooltip, tint/optional blur, independent appearance                                                     | No clipping, no focus theft, no dirty blur margins; safe envelope passes              |
| HUB-01        | DISPLAY-01, POC-02A                                    | Clock/date, network, battery, audio endpoint and status panel                                                                | Correct real status and device change events                                          |
| AUDIO-01      | HUB-01, POC-02A                                        | One-click switch, endpoint picker, volume read-back, shortcut and mixer                                                      | Confirmed switch/fallback and Bluetooth disconnect cases                              |
| ISLAND-01     | DISPLAY-01, POC-01A                                    | Activity state machine, priority queue, compact/expanded transitions, independent appearance                                 | Deterministic tests, no duplicate host, no focus theft                                |
| ISLAND-02     | ISLAND-01, POC-02B                                     | Real Spotify/Brave media and OS notifications                                                                                | Actual data, capability checks, denied-permission fallback and privacy                |
| ISLAND-03     | ISLAND-02, AUDIO-01                                    | Audio feedback, concurrent media/notifications and fullscreen handoff                                                        | End-to-end user flows                                                                 |
| SETTINGS-01   | DOCK-02, WINDOW-01, HUB-01, ISLAND-03                  | Control Orb and on-demand Slint Personalization Hub; independent Dock/Island controls; themes, pins, hotkeys and preferences | Live preview/apply/cancel/reset, persistence, safe geometry and recovery              |
| QA-01         | SETTINGS-01                                            | Core functional, visual, multi-monitor, DPI, soak and recovery tests                                                         | Acceptance matrix passes or PO-approved limitation                                    |
| OPT-01        | QA-01                                                  | Release profiling and optimization                                                                                           | Hard RAM cap \<=100 MB; optimize toward \<=50 MB; no regressions                      |
| PACK-01       | OPT-01                                                 | Install/portable packaging, Sparse Package identity, uninstall and recovery docs                                             | Clean per-user install/uninstall; identity and permissions verified                   |
| TFT-POC       | core stable + separate PO approval + policy permission | Optional offline feasibility; no live operation unless clearly permitted                                                     | GO only with verified permission, capture/accuracy/resource gates; otherwise DROPPED  |

TFT is not a core MVP dependency. No deadline, automatic commits, remote
repository or public release is implied.

## Task status workflow

PLANNED -\> IN PROGRESS -\> IMPLEMENTED / TECHNICAL REVIEW PENDING -\>
ACCEPTED; or BLOCKED / DROPPED. A POC is not accepted by compilation
alone. Manual PO tests must be explicitly recorded as PASS, FAIL or NOT
RUN.
