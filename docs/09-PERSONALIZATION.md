# Personalization and configuration v1.2

Status: core MVP requirement. UI values are initial proposals to tune in
UI-01. This specification does not authorize implementation before
ENV-01 and POC gates.

## Control Orb and Settings experience

One small circular gear at top-left, on the same logical top-surface
host as Island and Hub. Default host is primary HD; migrate the whole
group to free secondary 2K when primary is visibly occupied by
fullscreen/borderless gameplay or video; return when free; hide when
neither display is eligible. No duplicate gear and no redundant Settings
Dock pin by default.

Click opens a native centered Personalization Hub (Slint is the
preferred UI candidate, subject to POC-01A). Slint is the preferred UI
candidate for this on-demand settings window, subject to renderer POC
and memory budget. Categories: General, Dock, Dynamic Island, System
Hub, Windows, Displays, Audio, Themes, Performance and Hotkeys. Support
keyboard navigation, accessibility labels, Escape, reduced motion and
safe close behavior. Settings is created on demand and does not require
a second resident process.

## Independent appearance controls

Dock and Island settings are independent. Editing or resetting one must
not modify the other. A shared theme is an explicit action, not a live
binding between component values.

| Dock control            | Initial value | Suggested range                    |
|-------------------------|--------------:|------------------------------------|
| Base icon size          |        40 DIP | 28-60 DIP                          |
| Background tint         |      \#202832 | Valid RGB/hex or color picker      |
| Background transparency |           35% | 0-100%, subject to readability     |
| Material                |  Tinted glass | Off / tint / blur only if verified |
| Radius                  |        22 DIP | 0-32 DIP                           |
| Icon spacing            |        10 DIP | 4-16 DIP                           |
| Hover magnification     |          +45% | 0-70%, safe-envelope constrained   |
| Edge offset             |        14 DIP | 8-32 DIP                           |
| Motion                  |      Balanced | Reduced / fast / balanced / soft   |
| Icon style              |       Unified | Original / unified / custom        |
| Border/shadow           |        Subtle | Off / subtle                       |

| Dynamic Island control  |            Initial value | Suggested range                         |
|-------------------------|-------------------------:|-----------------------------------------|
| Overall scale           |                     100% | 70-120%, fit constrained                |
| Background tint         |                 \#090A0D | Valid RGB/hex or color picker           |
| Background transparency |                       5% | 0-80%, contrast constrained             |
| Material                |     Solid/tinted capsule | Solid / tint / blur only if verified    |
| Top offset              |                   12 DIP | 8-32 DIP                                |
| Motion                  |                 Balanced | Reduced / fast / balanced / soft        |
| Idle visibility         |            Small capsule | Small capsule / hide when idle          |
| Notification duration   |                5 seconds | 2-10 seconds, priority constrained      |
| Activity sources        | Media + OS notifications | Per-source toggles and privacy controls |

System Hub and Control Orb also have their own size/tint/transparency
controls within safe bounds. A component-specific reset changes only
that component. Common theme presets may initialize multiple components
only after explicit user action.

Transparency is background-only: 0% means opaque and 100% means fully
transparent. Text/icons must remain legible. Semantic alert colors
remain recognizable and must also use labels/icons. Never hide the only
recovery or exit control.

## Configuration model

CORE-01 chooses JSON or TOML and defines a typed, versioned schema. Do
not create duplicate sources of truth.

``` text
schema_version
appearance
  theme_id
  dock { icon_size_dip, tint_rgb, transparency_pct, blur_mode,
         radius_dip, icon_spacing_dip, hover_magnification_pct,
         edge_offset_dip, motion, icon_style, border, shadow }
  island { scale_pct, tint_rgb, transparency_pct, material, outline,
           edge_offset_dip, motion, idle_visibility, alert_duration_ms }
  hub { scale_pct, tint_rgb, transparency_pct, visible_metrics }
  orb { diameter_dip, tint_rgb, transparency_pct, motion }
windowing { common_scale, exclusions, restore_hotkey }
display { migration_enabled, dock_visibility, preferred_display_by_app }
audio { favorite_endpoint_ids, switch_hotkey, communications_role_opt_in }
activity { media_enabled, notifications_enabled, source_allowlist, redact, tft_enabled=false }
dock { pins, icon_mapping }
general { locale, autostart_opt_in, performance_profile, reduced_motion }
```

Validate finite numbers, color formats, bounds, imported asset sizes and
file types. Store locally under the user’s app data. Save atomically.
Preserve previous committed config on failed save. If config is corrupt,
retain a recoverable copy and load safe defaults with clear feedback. Do
not persist notification content, screenshots or secrets.

## Preview and persistence

- Open Settings with a draft copy of committed config.
- Each control updates only its own component’s preview snapshot;
  coalesce visual updates to render budget.
- Apply/Save validates values and safe geometry, writes atomically and
  promotes the draft.
- Cancel/Escape restores committed settings. If unsaved changes exist,
  offer Apply/Discard.
- Reset Dock or Island affects only that section. Reset all requires
  explicit confirmation.
- Theme apply affects only visual settings; never changes pins, audio
  favorites, notification permissions or window exclusions.
- Do not write the config file on every slider frame. Preview in memory;
  persist only on Apply/Save.
- Close Settings and release its UI resources when not in use. Measure
  repeated open/close and maximum preview states against the total 100
  MB cap.

## Safe geometry

Calculate maximum automatic envelopes for top group, Island alert, Dock
icon magnification, neighbor displacement, tooltip, border and shadow.
Recalculate on preview, commit, DPI change, resolution change and
monitor hotplug. Do not rely on arbitrary fixed pixel margins.

Never silently resize an existing window when a setting changes. If a
new setting would collide with a standardized window, explain the
conflict and offer explicit Restore Layout. Until accepted,
constrain/defer automatic hover or alert extents. Reject settings that
cannot fit supported displays. Manually maximized or moved windows
remain user overrides. If both displays are fullscreen, hide overlays
and defer nonessential alerts.

## Delivery gates

- UI-01: PO approves Orb and native Settings concept, independent
  Dock/Island controls, ranges, colors, preview and safe bounds.
- CORE-01: typed schema, validation, draft isolation, component reset,
  atomic save/migration and safe-area unit tests.
- DOCK-02/ISLAND-01: actual renderer applies independent appearance
  values.
- SETTINGS-01: live preview, Apply/Cancel/Reset, persistence and
  recovery.
- QA/OPT: measure all core scenarios, both displays and Settings open;
  total private resident working set \<=100 MB; optimize toward 50 MB.

## v1.2 implementation notes

- The Settings UI is on-demand and must not create a permanent helper
  process.
- The selected Slint renderer must support all controls, live preview,
  accessibility, keyboard navigation, and both display DPIs within the
  total RAM cap.
- The POC must compare the Settings-open memory delta as well as
  idle/normal overlay memory.
- Dock tint is the default. Blur is optional only after the POC proves
  that transparent overhang margins remain clean.
