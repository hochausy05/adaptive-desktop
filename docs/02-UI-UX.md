# UI/UX specification v1.2

Design direction: Adaptive Minimalism. Premium, restrained, clear and
useful. Numeric tokens are initial tuning values, not measured final
values. Use DIPs for UI geometry and convert through per-monitor DPI.

## Four visual components

1.  **Control Orb:** circular gear at top-left of the top-surface group;
    hover rotates subtly and scales about 10%; click opens centered
    Personalization Hub.
2.  **Dynamic Island:** near-black capsule at top-center; idle, media,
    transient alert and expanded controls.
3.  **System Hub:** compact top-right cluster with Wi-Fi/network, audio,
    battery and date/time.
4.  **Floating Dock:** bottom-centered, one Dock per eligible monitor;
    pinned/running apps, icon magnification and active indicators.

System Hub stays separate from Dock by default. Do not add date/time,
battery or Wi-Fi to the Dock in v1.2.

## Logical host and HWND strategy

Preferred: one logical Top Overlay Host containing Orb, Island and Hub;
two Dock hosts (HD and 2K); Personalization Hub on-demand. This gives
three resident overlay HWNDs plus Settings when open. POC-01A must
compare this with five independent overlay HWNDs (two Docks plus three
top surfaces). Grouping is conditional on reliable transparent
hit-testing, no focus theft, z-order correctness and acceptable renderer
behavior. If grouping fails, retain separate top HWNDs and measure
resource cost; do not sacrifice interaction correctness to reduce HWND
count.

## Visual tokens (initial DIP values)

| Token                                  | Initial value                              |
|----------------------------------------|--------------------------------------------|
| Control Orb diameter / top-left offset | 40 / 12                                    |
| Orb hover scale / gear rotation        | +10% / about 45 degrees                    |
| Dock base icon                         | 40                                         |
| Dock maximum hover icon                | 58-60                                      |
| Dock base height                       | 64-72                                      |
| Dock bottom offset                     | 12-16                                      |
| Dock hover magnification               | +45% initial; configurable                 |
| Dock corner radius                     | 20-24                                      |
| Island idle                            | 76 x 28                                    |
| Island compact                         | 160-320 x 40-48                            |
| Island automatic alert                 | up to 360 x 80-88                          |
| Island top offset                      | 10-12                                      |
| Hub height                             | 36-44                                      |
| Minimum safe clearance                 | 12 DIP outside measured automatic envelope |
| Hover/press transition                 | 120-220 ms, eased/spring                   |
| Island morph                           | 220-320 ms                                 |
| Display handoff                        | 300-450 ms, no duplicate visible copies    |

## Materials and alpha

- Tint/translucent background is the default material.
- DWM blur is optional and must pass the blur-vs-overhang POC. The Dock
  HWND may need to extend beyond the visible rounded background to allow
  magnified icons to rise above it. Blur must not make the transparent
  margin look like a blurred rectangle.
- If blur clips, smears or blurs empty margins, disable blur and use
  tint. Do not compromise icon clarity.
- The hit-test surface must match visible interactive content.
  Transparent empty pixels must not steal clicks from apps underneath.
- Keep text/icon contrast readable when users customize opacity and
  color.

## Dock behavior

- Bottom-center on each eligible display. Adapt width to pinned/running
  count with bounded overflow/scroll policy.
- Hover magnifies the nearest icon most and adjacent icons less; tooltip
  and active indicator are subtle.
- Dock base window must include the maximum hover envelope; visible
  background remains only around the dock body.
- Original/unified/custom icon styles. Import PNG/ICO initially; SVG
  only after safe parser review.
- Do not put System Hub into Dock by default. Native Windows taskbar
  remains available.

## Island and Hub behavior

- Island idle is small or optionally hidden. No duplicate clock.
- Media shows title/artist/artwork and only supported controls. Multiple
  sessions have a selector or active/recent priority.
- Notifications are OS-exposed only, permission-gated, privacy-redacted
  and deduplicated.
- Audio switch confirmation lasts about 2 seconds after read-back
  succeeds. If switch fails, show failure rather than success.
- Hub normal state is compact. Expanded panel offers network, audio
  device, volume, battery and native settings links where Windows does
  not expose a supported control.

## Uniform centered window geometry

- One global setting `s=0.72` by default; adjustable globally, suggested
  range 0.65-0.78. It is a linear screen scale, not area percentage.
- Target approximately 16:9, centered within a safe rectangle computed
  from actual monitor bounds/DPI and maximum automatic overlay
  envelopes.
- For a resizable ordinary window, calculate a 16:9 rectangle
  constrained by `s`, safe width/height and app limits. At 1920x1080
  with adequate safe area, nominal target is about 1382x778; at
  2560x1440, about 1843x1037.
- Fixed/min-size windows: preserve legal size and center only. Do not
  force League Client or Delta Force Launcher to a size they reject.
- Apply only after the app’s initial restore/placement settles. Respect
  manual resize, drag and maximize. No repeated enforcement loop.

## Display state

| Primary occupied | Secondary occupied | Top group | Dock                      |
|------------------|--------------------|-----------|---------------------------|
| no               | no                 | primary   | both                      |
| yes              | no                 | secondary | secondary only            |
| no               | yes                | primary   | primary only              |
| yes              | yes                | hidden    | none on occupied displays |
| yes              | absent             | hidden    | none on occupied display  |
| no               | absent             | primary   | primary                   |

“Occupied” means visible fullscreen or borderless game/video coverage,
not merely a process existing or foreground focus changing. If a game
remains visibly fullscreen on primary while the user works on secondary,
top group stays on secondary. Moving mouse/focus alone must not cause
oscillation. Both occupied -\> hide overlays and defer nonessential
alerts.

## UI review gate

UI-01 must show real-size mockups at actual HD/2K DPI,
idle/media/notification/audio states, maximum Dock hover, maximum Island
expansion, Control Orb, Settings live previews, window safe area,
fullscreen handoff, tint and blur variants, and the grouped/separate
host alternatives. PO approves before production UI implementation.
