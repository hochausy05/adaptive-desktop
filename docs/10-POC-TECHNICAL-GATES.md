# POC technical gates and risk mitigation v1.2

This document converts the five identified engineering risks and
subsequent implementation notes into mandatory POC checks. It does not
claim that any risk has already been solved.

## 1. POC-01A: renderer, HWND topology and memory

### Renderer matrix

Benchmark the same UI states using the Slint configurations available in
the pinned version: - Winit + software renderer (`winit-software`). -
Winit + Skia software (`winit-skia-software`). - Winit + Skia GPU
(`winit-skia`). - Winit + FemtoVG/OpenGL (`winit-femtovg`). -
FemtoVG/WGPU only if supported by the selected build and useful for the
Windows target.

Record exact Slint version, Cargo features, renderer, backend, GPU
driver and build profile. Skia GPU and Skia software are separate modes.
Software rendering may reduce GPU allocations but increase CPU and
system RAM; no renderer is presumed to win.

### HWND topology comparison

Benchmark two arrangements: 1. Five independent overlay HWNDs: Dock HD,
Dock 2K, Orb, Island, Hub. 2. Three resident overlay HWNDs: Dock HD,
Dock 2K and one Top Overlay Host containing Orb/Island/Hub. Also measure
the on-demand Personalization Hub open.

Choose grouping only if it passes: - Per-pixel transparent hit testing
and click-through in blank areas. - Interactive controls still receive
clicks. - `WS_EX_NOACTIVATE` and `WM_MOUSEACTIVATE` do not steal
foreground focus. - Correct z-order over desktop and benign test
windows, and no overlay over borderless game. - Winit message pump/style
state remains stable. - DPI changes, show/hide, move and resize do not
break the host.

If a single top host cannot provide correct input routing, use separate
top-surface HWNDs. Do not optimize HWND count at the expense of
interaction.

### Winit/Win32 message handling

- Obtain HWND using the pinned Slint version’s supported
  raw-window-handle integration where available.
- Test `WS_EX_NOACTIVATE` and `WS_EX_TOOLWINDOW`.
- Test `WM_MOUSEACTIVATE` -\> `MA_NOACTIVATE`.
- Avoid replacing the WndProc. If required, test same-thread
  `SetWindowSubclass`; call `DefSubclassProc` for unhandled messages and
  remove subclass before destruction.
- `SetWindowSubclass` cannot subclass across threads.
- Test `WM_NCHITTEST`; do not assume `HTTRANSPARENT` forwards across
  unrelated threads/processes.
- For true per-pixel click-through, test a layered-window alpha path.
  Windows documents that alpha-zero/color-keyed portions of a layered
  window pass mouse messages through. Verify compatibility with the
  chosen Slint renderer/composition model.
- Do not apply whole-window `WS_EX_TRANSPARENT` to an interactive
  overlay without a specific test; it may make the whole surface
  non-interactive.

### Dock hover overhang and material

- Dock host bounds must include the maximum magnified icon and neighbor
  displacement envelope.
- Visible rounded Dock background is drawn inside the host; surrounding
  pixels remain transparent.
- Start with tint fallback. Test DWM blur only as an optional mode. If
  the blur rectangle includes transparent margins or looks like a
  blurred sheet around the Dock, disable blur.
- Test at both real monitor DPIs with maximum hover, tooltip, shadow and
  bounce.
- Confirm no clipping, no dirty alpha edges and no click interception in
  transparent margins.

### Minimal visual harness

Do not build pixel-diff tooling in the first POC. Implement: -
`--demo=<state>` - `--capture-once` - `--report-dir=<path>`

States: idle, media, notification, audio-switch, dock-hover, gaming,
display-migration and settings.

Output: - PNG screenshots only on explicit debug request. - JSON with
HWND, styles, bounds, monitor, DPI, visibility/cloak, renderer/backend
and timestamp. - JSON resource report with process tree, private working
set, private bytes, CPU, GPU memory, handles and frame timing.

### Manual-only checks

The PO must manually verify: - Focus is not stolen when interacting with
overlays. - Mouse clicks pass through transparent areas and land on
underlying apps. - Hover feels smooth; no stutter or visual clipping. -
Z-order is correct over a borderless game. - Monitor unplug/replug and
physical display migration recover correctly. Screenshots cannot prove
these behaviors. Mark NOT RUN until physically tested.

## 2. POC-02B: Sparse Package and notification listener

- Keep `AdaptiveDesktop.exe` in a stable external staging folder.
- Build a signed identity package from the manifest using Windows SDK
  packaging/signing tools.
- Use a development self-signed certificate for local testing only.
  Import the public `.cer` to `Cert:\CurrentUser\TrustedPeople` for
  per-user trust. Keep the `.pfx` private and outside Git.
- Machine-wide trust in `LocalMachine` requires elevation; it is not
  required for normal per-user development. The app itself must run as a
  normal user.
- Do not assume Developer Mode removes the package signing/trust
  requirement.
- Register per user with
  `Add-AppxPackage -Path <identity.msix> -ExternalLocation <stable-staging-dir>`.
- Use a stable staging directory for Debug and Release. A script copies
  the chosen executable into staging. Re-register only if package
  identity, manifest or external location changes; do not re-register
  just because the source build folder changed.
- Request UserNotificationListener access explicitly. Verify granted,
  denied and revoked cases.
- If registration or permission fails, keep native notifications intact
  and disable notification aggregation; no scraping, bypass or forced
  elevation.

## 3. POC-02A: audio endpoint and switch adapter

- Enumerate `eRender` endpoints with `DEVICE_STATE_ACTIVE`; ignore
  inactive/unplugged endpoints.
- Subscribe to `IMMNotificationClient` for endpoint state and
  default-device changes.
- Classify the user’s Bluetooth headset’s Stereo endpoint separately
  from Hands-Free. `DEVICE_STATE_ACTIVE` alone does not distinguish
  profiles. Use endpoint properties/IDs and user confirmation; friendly
  name is a hint, not the only classifier.
- Save confirmed endpoint IDs for laptop speakers and Bluetooth Stereo.
  If the ID changes after reconnect/driver update, ask the PO to confirm
  again.
- Isolate any default-endpoint setter (candidate `IPolicyConfig`) behind
  one adapter. It is not a documented general public setter; review and
  test before production.
- After switch, read `GetDefaultAudioEndpoint` for intended roles and
  verify the returned endpoint ID. Do not alter Communications role
  unless the user opted in.
- Read target endpoint volume using
  `IAudioEndpointVolume::GetMasterVolumeLevelScalar`; do not set volume
  during switch. Windows normally maintains endpoint master volume.
  Display the read-back value.
- Test Bluetooth off/on, active Stereo and Hands-Free endpoints,
  app-specific pinned endpoints, failure and fallback to native Windows
  Sound settings.

## 4. POC-WINDOW-01: stable window placement

- Observe `EVENT_OBJECT_SHOW` and location changes with
  `SetWinEventHook` OUTOFCONTEXT.
- Do not resize immediately at the first SHOW event.
- Initial settling proposal: wait 150-300 ms after the last relevant
  geometry event, sample geometry at least twice, and restart debounce
  if geometry changes. Cap wait at about 1.5 seconds; if not stable,
  skip and log.
- Require top-level, visible, non-minimized, non-zero frame and
  `DWMWA_CLOAKED == 0`; also inspect owner, class, process, styles,
  monitor and DPI. Cloak state alone is not proof of readiness.
- Apply one common 72%/16:9 layout attempt with `SWP_NOACTIVATE` where
  appropriate. Read back after a short delay.
- If Electron/CEF or a launcher restores its own placement, do not fight
  it. Log and stop; no repeated `SetWindowPos` loop.
- `WS_THICKFRAME`/`WS_MAXIMIZEBOX` are hints. Actual app behavior and
  min/max constraints determine whether resize succeeds.
- For League Client and Delta Force Launcher, do not hardcode a
  resolution list. Respect current legal size; center only if resize is
  unsupported or refused.
- User drag, resize and maximize always override automation. Restore
  Layout is explicit.

## 5. Resource policy

- Hard RAM cap remains \<=100,000,000 bytes private resident working set
  across all app-owned processes. Target \<=50,000,000 bytes after
  optimization.
- CPU/GPU are measured and kept reasonable, not arbitrary hard caps.
  Idle CPU target \<=0.3%; sustained unexplained idle \>1% triggers
  investigation. Active GPU rendering is allowed for smoothness. Hidden
  surfaces do not busy-render.
- Report GPU dedicated/shared memory separately. Compare game
  FPS/frame-time behavior to a matched baseline.
