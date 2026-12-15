# BATCH-01 disposable POC

This isolated Rust package supports POC-01A renderer, overlay and native-window experiments. It is not production UI. POC-01B remains gated by Technical Review and Product Owner Acceptance.

## Toolchain and dependencies

- Rust/Cargo 1.100.1; `x86_64-pc-windows-msvc`; MSVC 19.52.37032; Windows SDK 10.0.26100.0.
- Slint and `slint-build` 1.19.1; Winit is provided through Slint.
- `windows` 0.62.2; `raw-window-handle` 0.6; `serde_json` 1; PNG encoder 0.17.
- Slint's `compat-1-18` feature is enabled because the pinned 1.19.1 compiler requires the compatibility opt-in for this UI. This adds no crate. The pinned `windows` crate's `Win32_UI_Shell` feature exposes `SetWindowSubclass`; it adds no dependency.
- `Cargo.lock` is retained. Do not update dependencies during this POC.

## Renderer matrix

The matrix builds exactly one renderer feature at a time, sequentially, into a shared target directory on D: (`D:\adaptive-desktop-batch-01-shared-target`). It checks at least 12 GB free before each build and refuses to overwrite existing evidence. Each run copies executables and SHA-256/build metadata to a unique `artifacts/batch-01/review-fix-binaries/<run-id>/<renderer>/` directory, with logs under the matching `review-fix-build-logs/<run-id>/`. Existing `renderer-binaries/`, build logs and runtime reports are preserved.

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File ./poc/batch-01/scripts/build-renderer-matrix.ps1
```

The build matrix result is written inside its unique `review-fix-binaries/<run-id>/renderer-build-matrix.json`. The earlier matrix files and artifacts are preserved. Renderer/topology/soak scripts default to dry-run and launch only when passed `-Launch`; each invocation selects one renderer, topology, state and animation. Runtime scripts write under a unique `artifacts/batch-01/review-fix/<run-id>/` directory and reject existing evidence paths. The resource sampler writes separate aggregate CSV, per-process CSV and summary JSON files.

## Running

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File ./poc/batch-01/scripts/run-renderer-screening.ps1 -Renderer femtovg -BinaryRunId 20261215T055245Z -Demo idle -Topology grouped -Animation size -DurationSeconds 300
```

`--demo` accepts `idle`, `media`, `notification`, `controls`, `dock-hover`, `all`, `interactive`, `settings`, and `soak` (plus retained legacy demo names). `interactive` remains open until the user closes it and rejects an automatic duration. `--topology` accepts `separate` and `grouped`. `--dock-animation` accepts `size` and `transform`. `--probe-window-transitions` enables hide/show, resize and move style probes. Runtime scripts do not launch unless `-Launch` is specified; review-fix builds alone do not verify renderer startup or desktop interaction. All content is mock data.

## Current limits

See `docs/POC-01A-REPORT.md` for current evidence and blockers. The review-fix Release builds and 22 unit tests passed, but corrected-source renderer startup, real pointer hover, focus preservation, cross-process click-through, Settings interaction, separate topology, DWM blur, performance benchmarks and mandatory manual desktop checks remain NOT RUN. Earlier short resource readings are provisional; Skia GPU and FemtoVG exceeded the hard working-set ceiling in those samples. Do not infer production renderer selection or architecture acceptance from this POC.
