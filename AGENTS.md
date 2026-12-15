# AGENTS.md - project instructions v1.2

## Authority and scope

- Read README, PRD, UI-UX, architecture, roadmap, acceptance, decisions,
  personalization and POC technical gates before implementation. Read
  the assigned task in full.
- Work on one approved task only. Do not silently implement later
  phases, add services, or expand scope. Report contradictions before
  changing a product requirement.
- Use the `main` branch only. Do not create secondary branches or pull
  requests.
- Product owner approves visual and runtime acceptance. Technical review
  and PO approval are separate from implementation. No auto-commit,
  push, publish, history rewrite or destructive cleanup unless
  explicitly requested.
- Commit or push only after Technical Review and Product Owner
  Acceptance, and only when explicitly requested. Never force-push or
  rewrite repository history.

## Product and platform guardrails

- Windows 11 x64 native Rust desktop companion; keep Explorer, Start,
  native taskbar, notification center and recovery paths available.
- No Electron, Tauri, embedded WebView, Chromium runtime, background
  cloud service, Python runtime, AI model for core functionality, DLL
  injection, game memory access, anti-cheat bypass, shell patching,
  drivers or forced Administrator execution.
- Slint is the preferred UI framework candidate. It is not an
  unconditional final choice: POC-01A must prove renderer, HWND style,
  focus, hit-testing, DPI, memory and visual requirements. Use
  Win32/windows-rs for OS integration. A custom Win32/Slint platform
  adapter or separate native overlay renderer is allowed only when POC
  evidence justifies it.
- Prefer one top-overlay host HWND for Control Orb + Dynamic Island +
  System Hub, two per-monitor Dock HWNDs, and an on-demand
  Personalization Hub. POC-01A must compare this with separate
  top-surface HWNDs. Do not force grouping if reliable hit-testing,
  non-activation or z-order cannot be achieved.
- No more than one visible Orb, Island and Hub globally. They migrate
  together from primary HD to secondary 2K. Dock is per eligible
  monitor.
- Blur is not a requirement at the cost of clean transparency. Tinted
  translucent background is the safe default. Enable DWM blur only if
  the measured HWND bounds, transparent margins, icon overhang and
  alpha/hit-test are visually correct.
- Keep unsafe Rust and COM boundaries small, documented and reviewed. Do
  not replace a Winit WndProc casually. Prefer a tested same-thread
  subclass or supported platform hook; preserve the original message
  chain.

## Resource constraints

- Hard ceiling: sum of private resident working set for the main process
  and every app-owned helper process must remain \<=100,000,000 bytes
  (100 decimal MB) at every recorded acceptance sample.
- Optimization target: \<=50,000,000 bytes after optimization in
  idle/normal use. Do not hide resource usage in helper processes.
- Record private bytes/commit, private working set, shared working set,
  dedicated/shared GPU memory, CPU, handles and frame pacing separately.
- CPU/GPU have no arbitrary hard cap in v1.2, but must remain
  reasonable: idle CPU target \<=0.3% average on the user’s machine;
  sustained unexplained idle CPU \>1% is an investigation trigger. No
  busy-loop rendering or unnecessary polling. GPU may be used for smooth
  active rendering; idle/hidden surfaces must not continuously present
  frames. Report GPU memory and test game impact.
- Do not claim resource compliance from a single screenshot or one Task
  Manager sample. Use the protocol in docs/05-ACCEPTANCE.md.

## Product behavior

- Common window geometry: initial 72% linear scale, approximately 16:9,
  centered inside computed safe bounds. No per-app size table. Respect
  app min/max constraints, fixed-size windows, manual moves/resizes and
  maximize. Never resize gameplay windows.
- Include Riot Client, League Client and Delta Force Launcher in
  eligible window detection, but center at the nearest legal size if
  they do not support the common resize target. Never force a resize or
  repeatedly fight app-managed restoration.
- Primary HD is the Windows primary monitor; secondary is 2K. Verify
  actual resolutions, DPI, refresh and physical arrangement during
  ENV-01.
- One-click audio switching is a core requirement for the user’s laptop
  speakers and separate Bluetooth headset. Enumerate active render
  endpoints, classify Stereo versus Hands-Free, use a separate switch
  adapter, read back actual default endpoint and current endpoint
  volume. Do not change Communications role unless the user explicitly
  opts in.
- Windows notifications are OS-exposed only and require
  identity/capability/consent. Use a Sparse Package experiment; if
  access is denied/unavailable, preserve native Windows notifications
  and report the limitation.
- TFT is optional, disabled by default, policy-gated and must not block
  core MVP. No game memory, injection, input automation, health,
  recommendations or MetaTFT data. No live capture/OCR unless explicit
  policy permission is verified and the PO approves.

## Overlay, renderer and harness rules

- POC-01A compares Slint Winit renderer variants available in the pinned
  version: software, Skia software, Skia GPU and FemtoVG (OpenGL; WGPU
  variant only if supported and useful). Record exact
  crate/features/toolchain.
- Compare at least: (a) five separate overlay HWNDs (two Docks + Orb +
  Island + Hub) and (b) grouped top host + two Dock HWNDs. Also measure
  on-demand Settings open.
- Test `WS_EX_NOACTIVATE`, `WS_EX_TOOLWINDOW`, `WM_MOUSEACTIVATE`,
  `WM_NCHITTEST`, Winit message-loop interaction, per-pixel
  alpha/layered-window hit-testing and same-thread subclassing. Do not
  assume `HTTRANSPARENT` forwards clicks to a different process/thread.
- Use a minimal debug harness: `--demo=<state>`, optional one-shot PNG
  capture, and JSON reports for HWND geometry/styles/DPI/monitor,
  RAM/CPU/GPU and renderer. No pixel-diff framework in the first POC.
- Manual tests are mandatory for focus theft, hover smoothness, z-order
  over borderless games, display unplug/replug and perceived animation
  quality. Codex must list these as NOT RUN until the PO tests them.

## Notifications, audio and windowing

- Sparse Package: keep app binaries in a stable external staging
  directory. Use a signed identity package. For development trust,
  import only the public `.cer` into the current user’s TrustedPeople
  store where possible; keep `.pfx` private and out of Git. Machine-wide
  trust is not required for normal runtime. Ask PO before
  certificate/package registration or any elevated action.
- Provide a stable ExternalLocation for Debug/Release; copy the selected
  build to staging rather than changing the registered path. Re-register
  only when package identity/manifest/ExternalLocation requires it.
- Audio: filter `DEVICE_STATE_ACTIVE` render endpoints; subscribe to
  endpoint state changes. Do not classify A2DP/HFP by display name
  alone; combine endpoint properties and user confirmation. Read volume
  after switching; do not rewrite volume unnecessarily.
- Window manager: event-driven. After `EVENT_OBJECT_SHOW` or location
  changes, debounce and sample until geometry is stable. Check visible,
  non-minimized, non-cloaked, non-zero top-level window. Apply once,
  verify, and stop if the app restores its own geometry or refuses. No
  resize retry loop.

## Engineering workflow

- Prefer a single Cargo package initially, typed state, bounded
  queues/caches, event-driven updates, explicit cancellation and RAII.
  Do not add an async runtime without a concrete need.
- Pin toolchain/dependencies only after ENV-01/POC; commit Cargo.lock
  for the application.
- Run `cargo fmt --all -- --check`,
  `cargo clippy --all-targets -- -D warnings`, `cargo test` and
  `cargo build --release` as applicable. Include exact commands/results.
  Linux-only checks are not Windows acceptance.
- Preserve native taskbar access. Roll back app-owned changes on exit
  and provide documented crash recovery. Never overwrite user config or
  modify global Windows settings silently.
- Update docs, ADRs, task status and CHANGELOG with actual results only.

## Task result template

Status: IMPLEMENTED / TECHNICAL REVIEW PENDING / BLOCKED (never
self-approve) Scope: implemented requirements and explicit exclusions
Changes: files/modules modified, dependencies and reasons Verification:
exact commands, pass/fail counts, runtime evidence, unavailable tests
Resource report: measurement method, scenarios, peaks, CPU/GPU/handles
Risks/blockers: failures, uncertainty, fallback and recovery Next gate:
what technical reviewer and PO must verify
