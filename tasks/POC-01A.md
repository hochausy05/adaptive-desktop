# POC-01A - Slint renderer and overlay window proof

Execute only after ENV-01 is accepted. Read AGENTS.md and
docs/03-ARCHITECTURE.md, docs/05-ACCEPTANCE.md and
docs/10-POC-TECHNICAL-GATES.md. This is a disposable POC, not production
UI. Do not implement full Dock/Island/Hub or modify shell settings.

## Goals

1.  Compare Slint renderer options available in the pinned release.
2.  Compare five independent overlay HWNDs with a grouped top host plus
    two Dock HWNDs.
3.  Verify Winit/Win32 styles, focus, click-through and message
    handling.
4.  Verify Dock hover overhang with tint and optional blur.
5.  Build the minimal demo/screenshot/JSON harness.

## Renderer variants

Test where supported by the chosen Slint version:

- `winit-software`
- `winit-skia-software`
- `winit-skia`
- `winit-femtovg`
- `winit-femtovg-wgpu` only if supported and useful

Record exact Slint version, Cargo features, backend, renderer and build
profile. Do not add every renderer to the eventual production build
unless justified.

## Window topologies

1. Five overlay HWNDs: Dock HD, Dock 2K, Control Orb, Island and Hub.
2. Three overlay HWNDs: Dock HD, Dock 2K and one Top Overlay Host
   rendering Orb/Island/Hub.

For each, test Settings open on demand. Report HWND count and
process-tree memory.

## Required scenarios

- Idle.
- Maximum Dock hover and neighbor magnification.
- Island expanded media.
- Island notification.
- System Hub expanded.
- All surfaces visible on both displays.
- Settings open and live preview.
- Hide/show and display DPI change.

## Input and HWND tests

- Obtain HWND using supported raw-window-handle integration where
  available.
- Test `WS_EX_NOACTIVATE`, `WS_EX_TOOLWINDOW`,
  `WM_MOUSEACTIVATE`/`MA_NOACTIVATE`.
- Do not replace WndProc. If necessary, test same-thread
  `SetWindowSubclass` and `DefSubclassProc`.
- Test interactive regions and transparent margins. Do not assume
  `HTTRANSPARENT` works across other processes. Test per-pixel alpha
  layered-window click-through only if compatible with the renderer.
- Test pointer capture and focus behavior.

## Dock material tests

- Dock host bounds include max icon overhang, neighbor displacement,
  tooltip, shadow and bounce.
- Compare tint fallback with blur only if available.
- Blur must not affect transparent margins or create a large rectangular
  blur sheet.
- Tint is accepted fallback and default if blur is imperfect.

## Minimal harness

Implement these debug flags:

- `--demo=<state>`
- `--capture-once`
- `--report-dir=<path>`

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

The executable name can be a placeholder. PNG capture must be explicit.
JSON must include renderer, HWND/style/bounds/DPI/monitor/visibility and
resource metrics. Do not build pixel diff.

## Measurement

- Release build without debugger.
- At least 5 minutes per stable scenario and 30-minute combined soak.
- Record private resident working set, private bytes, GPU
  dedicated/shared memory, CPU, handles, HWND count and frame timing.
- Hard RAM cap applies to total app-owned process tree: \<=100,000,000
  bytes. If POC harness itself causes overage, report and identify its
  incremental cost; do not hide helper processes.
- CPU/GPU have no arbitrary hard cap; idle CPU target \<=0.3%,
  investigate sustained unexplained idle \>1%. Hidden surfaces must not
  busy-render.

## Manual PO tests

Ask PO to test and record:

- Focus is not stolen when clicking Orb/Island/Hub.
- Transparent areas pass clicks to underlying apps.
- Dock hover is smooth and not clipped.
- Z-order with a borderless game.
- Monitor unplug/replug and actual HD/2K handoff.

Do not mark these PASS from screenshots alone.

## Deliverable

Create `docs/POC-01A-REPORT.md`, update ADR and CHANGELOG with actual
evidence, list variants not built and manual tests NOT RUN. Status must
be TECHNICAL REVIEW PENDING or BLOCKED; do not select production
renderer without PO/technical review.
