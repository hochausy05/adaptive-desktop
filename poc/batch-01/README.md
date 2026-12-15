# BATCH-01 disposable POC

This isolated Rust package supports POC-01A renderer, overlay and native-window experiments. It is not production UI. POC-01B remains gated by Technical Review and Product Owner Acceptance.

## Toolchain and dependencies

- Rust/Cargo 1.100.1; `x86_64-pc-windows-msvc`; MSVC 19.52.37032; Windows SDK 10.0.26100.0.
- Slint and `slint-build` 1.19.1; Winit is provided through Slint.
- `windows` 0.62.2; `raw-window-handle` 0.6; `serde_json` 1; PNG encoder 0.17.
- Slint's `compat-1-18` feature is enabled because the pinned 1.19.1 compiler requires the compatibility opt-in for this UI. This adds no crate. The pinned `windows` crate's `Win32_UI_Shell` feature exposes `SetWindowSubclass`; it adds no dependency.
- `Cargo.lock` is retained. Do not update dependencies during this POC.

## Renderer matrix

The matrix builds exactly one renderer feature at a time, sequentially, into a shared target directory on D: (`D:\adaptive-desktop-batch-01-shared-target`). The script checks at least 12 GB free before each build and refuses to overwrite an existing renderer artifact directory. It copies each executable to `artifacts/batch-01/renderer-binaries/<renderer>/`, writes SHA-256/build metadata, and preserves compiler logs under `artifacts/batch-01/renderer-build-logs/`.

```powershell
./poc/batch-01/scripts/build-renderer-matrix.ps1
```

New matrix results are written to `poc/batch-01/renderer-matrix-results.json`. The earlier `renderer-build-results.json` is preserved as prior-attempt evidence. Runtime selection screens and resource sampling are provided by `run-renderer-screening.ps1` and `run-benchmarks.ps1`; topology and soak scripts are available but require a stable foreground session because they show desktop surfaces.

## Running

```powershell
artifacts/batch-01/renderer-binaries/femtovg/adaptive-desktop-batch-01-poc.exe --demo=idle --renderer=femtovg --topology=grouped --capture-once --report-dir=artifacts/batch-01
```

`--demo` accepts `idle`, `media`, `notification`, `controls`, `dock-hover`, `all`, `settings`, and `soak` (plus retained legacy demo names). `--topology` accepts `separate` and `grouped`. `--dock-animation` accepts `size` and `transform`. `--duration-seconds` closes the demo after the requested time. Reports and PNG screenshots are saved in the explicit report directory. All content is mock data.

## Current limits

See `docs/POC-01A-REPORT.md` for the current evidence and blockers. Short renderer starts verify explicit selection but are not five-minute performance benchmarks. Real pointer hover, focus preservation, cross-process click-through, Settings interaction, separate topology, DWM blur and mandatory manual desktop checks remain incomplete. Resource readings from the short screening runs are provisional, and Skia GPU/FemtoVG exceeded the hard working-set ceiling in the captured samples. Do not infer production renderer selection or architecture acceptance from this POC.
