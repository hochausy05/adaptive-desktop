# Product requirements (PRD) v1.2

Status: product baseline approved in conversation; implementation and
technical gates pending. Date: 2026-12-15.

## Goal

A premium, minimal and activity-aware Windows 11 desktop companion, not
an operating-system replacement. The user watches YouTube/Facebook in
Brave, uses Spotify, plays TFT and Delta Force, uses MetaTFT, and
programs or watches films on a 2K display. The HD display is Windows
primary and is mainly used for games. The user frequently switches
between laptop speakers and a separate Bluetooth headset.

## Product requirements

| ID  | Requirement                                                                                                                                                                                                         | Priority              |
|-----|---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|-----------------------|
| R01 | Bottom-centered floating Dock on each eligible display; pinned/running apps, launch, switch, minimize/restore, reorder and unpin                                                                                    | Must                  |
| R02 | Premium restrained hover magnification, adjacent icon response, tooltip, active indicator, original/unified/custom icons                                                                                            | Must                  |
| R03 | One global top-center Dynamic Island: idle, media, transient alert, expanded controls and concurrent activity                                                                                                       | Must                  |
| R04 | Spotify and Brave YouTube media metadata/control through supported Windows session data; unsupported controls disabled                                                                                              | Must                  |
| R05 | Windows notifications including Brave/Facebook only when exposed by Windows and permission granted; no scraping/private APIs                                                                                        | Must, API gate        |
| R06 | One global top-right System Hub with clock/date, network, battery/charging, active audio endpoint and volume                                                                                                        | Must                  |
| R07 | One-click switch between the user’s laptop speakers and separate Bluetooth Stereo endpoint when active; endpoint picker and shortcut; verify success by read-back                                                   | Must, API/device gate |
| R08 | Per-app volume mixer for Brave, Spotify and games when exposed by Core Audio; native settings fallback                                                                                                              | Must                  |
| R09 | Normalize eligible ordinary windows to a shared 72% linear scale, approx. 16:9, centered within measured safe bounds; respect manual actions                                                                        | Must                  |
| R10 | Riot Client, League Client and Delta Force Launcher are eligible; fixed-size/min-size restrictions are respected; gameplay excluded                                                                                 | Must                  |
| R11 | HD primary + 2K secondary. One Control Orb/Island/Hub group migrates together to the free secondary when primary is occupied by fullscreen/borderless gameplay or video; no duplicate. Dock is per eligible monitor | Must                  |
| R12 | If both displays are occupied, hide overlays and defer nonessential alerts. Handle hotplug, sleep, DPI, resolution and primary changes                                                                              | Must                  |
| R13 | Native Personalization Hub opened by Control Orb; theme, icon mapping, pins, window scale, display preference, audio favorites, exceptions and feature toggles; safe local persistence                              | Must                  |
| R14 | Total app-owned private resident working set \<=100,000,000 bytes; optimize toward \<=50,000,000 bytes. CPU/GPU measured and kept reasonable; no needless idle work                                                 | Must                  |
| R15 | TFT experiment limited to round and gold only; special alerts for carousel/PvE/augment only if policy and technical gates pass. No health, advice, MetaTFT data or input automation                                 | Optional / disabled   |
| R16 | Preserve Windows native taskbar, Start, tray and system settings as accessible fallback; reliable exit/recovery                                                                                                     | Must                  |
| R17 | One circular gear Control Orb at top-left of top-surface host; opens centered Personalization Hub; no redundant default Settings pin in Dock                                                                        | Must                  |
| R18 | Dock and Island appearance settings are independent: size, background color, transparency, material/effects and live preview; independent save/reset                                                                | Must                  |
| R19 | Recalculate safe envelopes for appearance settings on both displays; clamp/reject unsafe values; never silently resize existing user windows                                                                        | Must                  |
| R20 | POC-01A must compare renderers, overlay HWND topology, input/focus behavior, blur/tint and memory with all surfaces present                                                                                         | Must, POC gate        |
| R21 | Provide minimal development harness with demo states, optional PNG capture and JSON diagnostics; no pixel-diff framework required for initial POC                                                                   | Must for development  |
| R22 | Notification identity experiment uses a signed Sparse Package with per-user registration where feasible; normal app runtime remains unelevated                                                                      | Must, API gate        |
| R23 | Audio endpoint discovery filters active render endpoints, distinguishes Bluetooth Stereo from Hands-Free and reads back actual endpoint/volume                                                                      | Must, device gate     |
| R24 | Window manager waits for stable app-managed geometry, applies at most one normalization attempt and logs fixed-size/refused-resize exceptions                                                                       | Must                  |

## User-facing layout

- Control Orb: top-left.
- Dynamic Island: top-center.
- System Hub: top-right.
- Floating Dock: bottom-center on each eligible display.
- System Hub remains separate from Dock in v1.2; integrated-Dock
  placement is not in scope unless PO changes the decision later.
- Orb, Island and Hub have independent appearance settings where
  appropriate, but migrate as one logical top group.

## Usage flows

- Normal desktop: Dock on both displays; top group on primary HD only.
  Apps open centered at common 72%/16:9 starting geometry if eligible.
- Media: Spotify or YouTube in Brave appears in Island; active/recent
  session is prioritized; user can choose between sessions.
- Audio: one click switches favorite speaker/Bluetooth Stereo pair; app
  confirms actual default endpoint before showing success; endpoint
  volume is read back from Windows.
- Game on HD: hide Dock on occupied HD; move top group to free 2K. If 2K
  is also occupied, hide all overlays. Do not alter gameplay windows.
- Window layout: wait for app restore/settling behavior, then apply one
  layout attempt. If the launcher is fixed-size, center at its legal
  size and log the exception.
- Personalization: click Orb, adjust Dock or Island independently,
  preview, apply/cancel or reset that section. A shared theme only
  affects multiple sections when explicitly applied.

## Non-goals

No complete shell replacement, custom Explorer/Start menu, shell patch,
driver, kernel modification, deep third-party app modification, forced
game windowing, game memory access, anti-cheat bypass, live game advice,
game automation, screen scraping, cloud backend, account login or
arbitrary app integrations. TFT live data is not part of core MVP.
Split/tile layouts and thumbnail previews are later enhancements.

## Acceptance principle

A mockup or compile success is not a delivered integration. Mandatory
Windows features require real-machine evidence. If an API, permission,
device or application constraint blocks a Must feature, report the exact
limitation and request PO approval for a fallback; do not silently claim
completion.
