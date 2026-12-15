# Technical architecture v1.2

## Target stack and decision status

- Rust stable, `x86_64-pc-windows-msvc`, Windows 11.
- `windows-rs` for typed Win32, WinRT and COM bindings.
- **Slint is the preferred UI candidate**, especially for
  Personalization Hub and reusable components. POC-01A must determine
  whether its Winit backend and selected renderer can satisfy overlay
  window styles, input routing, transparent regions, multi-DPI and
  memory constraints.
- Renderer candidates available in the selected Slint release: Winit +
  software, Skia software, Skia GPU, FemtoVG/OpenGL and optionally
  FemtoVG/WGPU. Exact features and crate version are pinned only after
  POC.
- Do not commit to Skia, FemtoVG, software or a custom renderer based on
  assumptions. Benchmark actual product states.
- If Winit HWND customization is unreliable, evaluate a custom Slint
  platform backend/window adapter or a native Win32 overlay host with
  Slint for Settings. Do not rewrite all UI in Direct2D unless a
  measured blocker justifies it.
- No Electron, Tauri, WebView, Chromium, background cloud service,
  Python runtime or mandatory external process.

## Preferred HWND topology (POC decision)

Preferred grouping: - 1 top overlay host HWND: Control Orb + Dynamic
Island + System Hub. - 1 Dock HWND on HD. - 1 Dock HWND on 2K. - 1
Personalization Hub HWND only while Settings is open. This is three
resident overlay HWNDs and four while Settings is open. Compare against
five independent resident overlay HWNDs (two Dock + Orb + Island + Hub)
and six with Settings. Grouping is not final until hit-test, focus,
z-order, DPI and rendering pass. If a single top host cannot provide
reliable transparent click-through and interactive regions, use separate
top HWNDs rather than compromising input correctness.

## POC-01A renderer matrix

Record exact Slint version, Cargo features, backend and environment
selection. Candidate runtime values documented by Slint include: -
`winit-software` - `winit-skia-software` - `winit-skia` -
`winit-femtovg` - `winit-femtovg-wgpu` where available and useful
Software avoids GPU rendering for that renderer path but does not
eliminate all DWM/window/compositor failure modes. Skia GPU, Skia
software and FemtoVG are distinct configurations. Measure rather than
infer memory use. Note software renderer feature limitations that affect
transforms/scaling and text. The final feature set must match actual UI
needs.

## Winit / HWND integration

- Where supported by the pinned Slint release, enable raw-window-handle
  0.6 and obtain the native window handle through documented Slint APIs.
- Test setting `WS_EX_NOACTIVATE` and `WS_EX_TOOLWINDOW` on the created
  HWND and verify styles remain stable across show/hide/resize.
- Test `WM_MOUSEACTIVATE` returning `MA_NOACTIVATE` for non-activating
  overlay interactions.
- Do not replace the WndProc by default. If a message hook is required,
  test `SetWindowSubclass` on the HWND’s owning UI thread and forward
  unhandled messages using `DefSubclassProc`. Remove the subclass before
  HWND destruction. Never subclass across threads.
- Test `WM_NCHITTEST` and per-pixel alpha click-through. `HTTRANSPARENT`
  is not assumed to pass events to an unrelated process/thread. For
  layered windows, Windows documents alpha-zero/color-key hit testing;
  verify whether this path is compatible with the selected renderer.
  Avoid blanket `WS_EX_TRANSPARENT` on interactive windows because it
  may make all content non-interactive.
- Test focus, keyboard navigation, pointer capture, touch/pen if
  relevant, and game Borderless z-order manually.

## Dock hover and material

- The Dock HWND may be taller/larger than the visible Dock body so icons
  can magnify beyond the background without clipping.
- Render the visible background as a rounded tinted surface inside the
  host bounds. Transparent margins must remain truly transparent and
  click-through.
- Tint is default. Enable DWM blur only if the entire
  overhang/margin/alpha shape looks correct on both displays. If blur
  affects empty margins or creates a rectangular blur sheet, use tint
  fallback.
- Measure visual envelope including icon displacement, tooltip, shadow,
  border and bounce. Safe-area calculations use this envelope, not the
  visible Dock background alone.

## Logical modules

    src/
      main.rs
      app/                  # lifecycle, event bus, reducer, command dispatch
      model/                # pure domain types and policies
      platform/windows/     # Win32/WinRT/COM/DPI/monitor APIs, safe wrappers
      display/              # topology, per-monitor DPI, occupancy, host migration
      windowing/            # WinEvent tracking, eligibility, geometry, settling
      render/               # Slint/native renderer, shared resources, scheduler
      overlays/             # top host, per-monitor Dock surfaces, hit testing
      dock/                 # pins, running windows, hover and icon mapping
      island/               # activity priority, queue and transitions
      hub/                  # system status and quick controls
      control_orb/          # gear and Settings entry point
      settings/             # typed schema, draft/preview, validation, persistence
      personalization/      # on-demand Slint Settings UI
      providers/
        media/
        notifications/
        audio/
        power_network/
      diagnostics/          # CLI demos, screenshots, JSON and resource reports
      experimental/tft/     # disabled; fixtures only until policy gate passes

## Data flow

`OS/provider event -> bounded typed queue -> reducer -> immutable view model -> dirty render -> user command -> provider/OS action -> confirmed state event`.
Do not block the UI thread with COM/WinRT. Use correct COM apartments
and callback lifetimes. No unbounded queues, polling loops, icon caches
or notification history. No notification body persistence by default.

## Platform integration contracts

| Area                      | Candidate API                                                                                                                    | Rules and fallback                                                                                                                                                                                |
|---------------------------|----------------------------------------------------------------------------------------------------------------------------------|---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| Display/DPI               | EnumDisplayMonitors, GetMonitorInfo, QueryDisplayConfig, GetDpiForWindow, WM_DPICHANGED, WM_DISPLAYCHANGE                        | Per-Monitor DPI Awareness V2; real topology; hotplug/resume; no hardcoded left/right coordinates                                                                                                  |
| Window events             | EnumWindows, SetWinEventHook OUTOFCONTEXT, DwmGetWindowAttribute(DWMWA_CLOAKED), GetWindowPlacement, GetWindowRect, SetWindowPos | Message loop required; debounce after final geometry change; sample stability; ignore app-owned overlays, children, popups, minimized/cloaked/zero-size windows; one layout attempt and read-back |
| Window resize eligibility | GWL_STYLE/GWL_EXSTYLE, WS_THICKFRAME, WS_MAXIMIZEBOX, current frame/client size and observed response                            | Styles are hints, not proof. Respect min/max constraints and app-specific custom window procedures. If resize is refused or reverted, stop and center legal size if possible                      |
| Fullscreen occupancy      | Per-monitor visible bounds, window styles/z-order, foreground/visibility events and bounded reconciliation                       | Borderless gameplay and video; ordinary maximized windows are not automatically fullscreen; never inspect game memory                                                                             |
| Slint/renderer            | Slint Winit backend, renderer variants, raw-window-handle where enabled                                                          | POC-01A selects final configuration; no assumption that styles or click-through work until tested                                                                                                 |
| Notifications             | UserNotificationListener + signed Sparse Package external location                                                               | Package identity, manifest capability and user consent required; deny/unavailable -\> gracefully disable aggregation; native notifications remain                                                 |
| Media                     | GlobalSystemMediaTransportControlsSessionManager (GSMTC)                                                                         | Test Spotify and Brave actual sessions, metadata and controls; unsupported fields/actions omitted                                                                                                 |
| Audio                     | MMDevice/Core Audio, IMMNotificationClient, IAudioEndpointVolume                                                                 | Filter active render endpoints; classify Bluetooth Stereo/Hands-Free using endpoint properties plus user confirmation; read volume after switch                                                   |
| Default audio switch      | Isolated COM adapter (candidate IPolicyConfig)                                                                                   | Not a documented general public setter. POC required, code isolated, role policy explicit, verify actual default endpoint. Fallback native Windows selector; no false success                     |
| System status             | GetSystemPowerStatus, power notifications, native network status, local clock                                                    | Handle no battery, charging, Wi-Fi/Ethernet and unavailable controls                                                                                                                              |
| Taskbar coexistence       | Keep Explorer; test AppBar/work-area only if needed                                                                              | No shell patch or permanent hide hack; native Start/taskbar recovery remains                                                                                                                      |

## Sparse Package and notification identity

- Use a signed identity package with a stable `ExternalLocation`; app
  binaries remain outside the package.
- Keep Debug and Release output in a fixed staging directory. Copy the
  selected executable into staging so the package ExternalLocation does
  not change between build modes.
- Use a development self-signed certificate only for local testing.
  Import the public `.cer` to `Cert:\CurrentUser\TrustedPeople` for
  per-user trust where applicable. Keep `.pfx` and private key outside
  the repository. Machine-wide trust requires elevation and is not
  needed for ordinary per-user development.
- Registration uses
  `Add-AppxPackage -Path <identity.msix> -ExternalLocation <staging-dir>`
  after package signing. Script should detect existing registration and
  update/unregister/re-register only when required by manifest/package
  identity changes.
- `UserNotificationListener.RequestAccessAsync` must be called with
  clear user consent. No bypass, silent access or admin runtime.

## Audio endpoint rules

- Enumerate `eRender` endpoints with `DEVICE_STATE_ACTIVE`; subscribe to
  `IMMNotificationClient` state and default-device events.
- `DEVICE_STATE_ACTIVE` is necessary but not sufficient to distinguish
  Stereo from Hands-Free. Inspect endpoint properties and IDs, use
  friendly names only as a hint, and ask the PO to confirm the correct
  Bluetooth Stereo endpoint. Never auto-select a Hands-Free endpoint
  merely because its name resembles the headset.
- Persist stable endpoint IDs for the configured
  laptop-speaker/Bluetooth-Stereo pair; gracefully handle endpoint IDs
  changing after driver/device changes.
- After switching, query `GetDefaultAudioEndpoint` for the intended
  roles and compare the returned endpoint ID with the target. Do not
  report success before read-back.
- Read `IAudioEndpointVolume::GetMasterVolumeLevelScalar` after switch;
  do not write the volume during switching. Preserve Communications role
  unless explicitly enabled by user.
- If an app has pinned its own audio endpoint, it may not follow the
  system default; report this rather than claiming all app audio moved.

## Window settling and placement

- On `EVENT_OBJECT_SHOW` and relevant location changes, create/update a
  pending candidate; do not immediately resize.
- Initial debounce proposal: wait 150-300 ms after the last relevant
  geometry event, then sample geometry at least twice. If it changes,
  restart debounce. Use a bounded maximum wait (initial proposal 1.5
  seconds); if never stable, skip and log.
- Before layout, require visible, not minimized, not cloaked
  (`DWMWA_CLOAKED == 0`), non-zero frame, top-level eligible window,
  known monitor/DPI and no manual drag/resize in progress. Cloak state
  alone does not prove readiness.
- Apply common 72%/16:9 geometry once with `SWP_NOACTIVATE` where
  appropriate. Read back actual frame after a short verification delay.
  If the application restores its old geometry or refuses resize, stop;
  do not repeatedly fight it.
- For fixed/min-size launchers (including possible League Client/Delta
  Force behavior), determine legal size from actual constraints/observed
  behavior; center at the nearest legal size. Do not hardcode example
  resolution lists as universal facts.
- User drag, resize and maximize override automation. Provide an
  explicit Restore Layout action.

## Diagnostics and lifecycle

- Minimal debug harness only: command-line `--demo=<state>`, optional
  `--capture-once`, `--report-dir=<path>`. Required demo states include
  idle, media, notification, audio-switch, dock-hover, gaming,
  display-migration and settings.
- PNG screenshot is local and opt-in. JSON report records
  renderer/backend, HWNDs, styles, bounds, DPI, monitor ID,
  visibility/cloak, z-order observations where available, RAM, CPU, GPU
  memory and timestamps. No pixel-diff system in the first POC.
- Manual PO tests remain mandatory for focus theft, perceived hover
  smoothness, z-order over borderless game, unplug/replug and physical
  monitor transitions.
- Release hooks/callbacks and COM/graphics resources on exit, lock,
  sleep, monitor removal and device loss. Device loss must recover or
  fall back; software renderer does not remove all DWM/window failures.

## Resource and privacy policy

- Hard cap: total app-owned private resident working set \<=100,000,000
  bytes at every recorded acceptance sample, including helper processes
  and Settings open. Target \<=50,000,000 bytes after optimization in
  idle/normal use.
- CPU/GPU are monitored, not assigned an arbitrary hard cap in v1.2.
  Idle CPU target \<=0.3% average; sustained unexplained idle \>1% is
  investigated. Active GPU rendering is allowed for quality; hidden/idle
  surfaces must not busy-render. Report dedicated/shared GPU memory and
  compare game performance to baseline.
- Bounded logs. Redact notification content and device identifiers by
  default. No screenshots, notification text or telemetry sent remotely.
  TFT capture remains disabled unless policy and PO gates pass.
