# POC-01A — Renderer & Overlay Architecture Report

**Status: TECHNICAL REVIEW PENDING.** This remains a disposable experiment. No production renderer, window topology, or architecture is accepted. POC-01B remains locked pending Technical Review and Product Owner Acceptance.

## Scope and preservation

This continues the existing POC; it does not implement production Dock/Island/Hub behavior. Work remained on `main` in the existing worktree. No commit, push, package/certificate registration, system installation, `cargo clean`, or artifact cleanup was performed. The earlier successful `artifacts/batch-01/smoke-software/` evidence and the prior failed `poc/batch-01/renderer-build-results.json` were preserved. The older report's statement that the renderer matrix was blocked by F: exhaustion describes the earlier attempt and is superseded by the new shared-target build results below.

## Environment and disk audit

### Initial fixed-volume audit

| Volume | Free before new build | Use |
|---|---:|---|
| C: | 7.47 GB | Cargo caches and system volume |
| D: | 52.22 GB | Selected shared build target |
| F: | 1.36 GB | Repository and existing artifacts; not selected for compilation |

Before compilation, `target/poc/` occupied 3.794 GB (12,211 files): `check` 1.057 GB, `software` 1.622 GB, `skia-software` 1.115 GB; the old `skia-gpu` and `femtovg` target directories were effectively empty. Cargo registry cache occupied 0.406 GB (16,169 files); Cargo git cache was absent. Existing smoke artifacts occupied 66,373 bytes. No prior target or artifact directory was deleted.

The new renderer builds used one shared target: `D:\adaptive-desktop-batch-01-shared-target`, one renderer at a time. Free space before the first build was 49.48 GB. The script enforces a 12 GB minimum before each build. See `poc/batch-01/renderer-matrix-results.json` and `artifacts/batch-01/renderer-build-logs/` for per-build metadata and logs. The old failed matrix record was not overwritten.

After builds and short runs, free space was C: 7.45 GB, D: 48.00 GB, F: 1.30 GB. The shared D: target occupied 4.21 GB; all `artifacts/batch-01/` files occupied 0.052 GB. The pre-existing `target/poc/` remained intact at about 3.79 GiB (4.07 GB decimal). No cleanup was performed.

### Machine

- Windows 11 Home Single Language x64, version 10.0.26200/build 26200.
- Rust/Cargo 1.100.1; target `x86_64-pc-windows-msvc`; MSVC 19.52.37032; Windows SDK 10.0.26100.0.
- Earlier ENV-01 report recorded linker 14.52.37025; current `link.exe /?` reported 14.52.37032.0. This is a version observation, not a failed link.
- Intel Core i5-12500H, 16 GB RAM, RTX 3060 Laptop GPU. WMI also reported Intel Iris Xe Graphics. Driver versions observed: Intel 32.0.101.7084; NVIDIA 32.0.16.2147.
- AOC 24G50Z primary at 1920×1080/240 Hz, AOC Q24G2 secondary at 2560×1440/165 Hz to its left, both at 100% scaling; laptop panel disabled. These topology and scaling values are PO-confirmed ENV-01 results. Runtime monitor sampling showed bounds `0,0–1920,1080` primary and `-2560,0–0,1440` secondary, 96 DPI for sampled windows.

## Implementation in this continuation

- Kept the existing Rust 2024 POC, Slint 1.19.1, Winit, `raw-window-handle` 0.6 and lockfile. No crate was added or upgraded. Added only the pinned `windows` crate's `Win32_UI_Shell` feature for `SetWindowSubclass` bindings.
- Added explicit renderer selection and startup failure when the requested renderer does not match the renderer compiled into that binary. The Release matrix used exactly one renderer Cargo feature per build.
- Added pure Dock distance/magnification and safe-envelope logic; eight placeholder icons, distance-based scale/neighbor displacement and easing; size and transform animation modes; representative Island, Hub, Orb and Settings preview states; and grouped/separate construction paths.
- Added a same-thread RAII subclass using `SetWindowSubclass`, `DefSubclassProc` and `RemoveWindowSubclass`; unhandled messages are forwarded. `WM_MOUSEACTIVATE` and `WM_NCHITTEST` are handled by the adapter. Runtime reports showed successful installation on the grouped windows, but no physical overlay click occurred.
- Added style and z-order probes, renderer build/smoke scripts, a process/resource sampler, and focused pure-logic/CLI/report tests.
- Runtime reports record screenshots and JSON for each short demo. A report-serialization bug was found: final shutdown rewrote `capture_requested` as false after the PNG capture. The source now preserves the flag in the final report; this correction was compiled but not runtime re-tested.

## Verification

### Build matrix

All four Release builds completed successfully with Slint 1.19.1 and the single shared target. Build times are from the matrix script; executable SHA-256 values are for the copied binaries.

| Build renderer | Cargo feature | Build | Seconds | Copied executable | SHA-256 |
|---|---|---:|---:|---|---|
| Software | `renderer-software` | PASS | 43.29 | `artifacts/batch-01/renderer-binaries/software/` (10,485,760 bytes) | `3912a1fd5da6df4b868637dcd50404d3f9568c6bdeda5e62acbf83644b0cebba` |
| Skia Software | `renderer-skia-software` | PASS | 41.24 | `artifacts/batch-01/renderer-binaries/skia-software/` (13,763,072 bytes) | `ee1f3b28a81bc6c731b44300bf42edf1b8fc1f49be81d44015091b6fe50f3b91` |
| Skia GPU | `renderer-skia` | PASS | 48.28 | `artifacts/batch-01/renderer-binaries/skia-gpu/` (19,244,032 bytes) | `86115ca8db09e3461339d9e0d5fbced00c155c5ad2fb942c526e3c5ba54edca2` |
| FemtoVG/OpenGL | `renderer-femtovg` | PASS | 5.85 | `artifacts/batch-01/renderer-binaries/femtovg/` (10,093,056 bytes) | `ce8cf3885d62fe8051f8984458f1b737b167cecfe6c0ef704b66f0bdd9a71c6e` |

Every copied executable was SHA-256 checked against its build metadata. Runtime ran each exact copied binary. Across 24 short grouped runs (each planned for 5 seconds: 4 renderers × idle/Dock-hover/all × size/transform), all reports recorded requested renderer equal to compiled renderer and `renderer_initialized_without_fallback: true`; screenshots were produced for each run. FemtoVG reported OpenGL. Software and Skia Software reported CPU software. Skia GPU initialized as Slint's `skia` renderer; the harness did not expose a more specific GPU API, so that API is **NOT AVAILABLE**. These are renderer startup checks, not a completed visual or performance matrix. The PowerShell process object's exit code was null after `WaitForExit`, so process exit codes for these 24 runs are **NOT AVAILABLE**; the original runner record appropriately remains `FAIL_OR_INCOMPLETE`. See `poc/batch-01/runtime-smoke-verification.json`, `poc/batch-01/renderer-screening-results.json`, and `artifacts/batch-01/renderer-screening/`.

### Rust checks

Latest source check after the style/report fixes:

```text
cargo fmt --manifest-path poc/batch-01/Cargo.toml --all                  PASS
cargo clippy --locked --release --manifest-path poc/batch-01/Cargo.toml --all-targets -- -D warnings   PASS
cargo test --locked --release --manifest-path poc/batch-01/Cargo.toml    PASS (11 passed, 0 failed)
cargo build --locked --release --manifest-path poc/batch-01/Cargo.toml   PASS (default FemtoVG)
```

The 11 tests cover CLI valid/invalid arguments, renderer mapping and binary/runtime name matching, topology window count/component mapping, Dock magnification and safe envelope, and JSON serialization. The four single-feature renderer Release builds above also passed. The post-run changes that reapply overlay styles after hide/show/resize/move and retain the final capture flag passed Clippy, unit tests and a Release build; they were **not** followed by another visible runtime run.

After those source fixes, each of the four single-renderer Release configurations was compiled again, sequentially into the shared target (Software 3.69 s, Skia Software 4.01 s, Skia GPU 4.32 s, FemtoVG 3.54 s; all exit 0). These source-current builds are recorded in `poc/batch-01/latest-source-build-matrix.json`. The already-copied runtime-test binaries remain the earlier versions; their SHA-256 values still identify the binaries that generated the preserved runtime evidence.

## Runtime findings and limitations

### Dock, representative states and topology

- The pure hover model returns a bounded 1.45 maximum scale at the nearest icon and decreasing scales for neighbors; safe-envelope logic covers eight icon slots. Unit tests pass.
- Short Dock-hover screenshots exist for both animation modes and all renderers. Visual inspection of a saved Software screenshot did not establish a reliably magnified nearest icon or smooth neighbor motion. Real pointer tracking, animation quality, clipping under maximum hover and transform-vs-size visual comparison remain **NOT VERIFIED**. Do not use the short screenshots as proof of the hover requirement.
- UI code contains the requested Island idle/media/notification/controls states, Hub compact/expanded states, Orb idle/hover and independent Settings Dock/Island preview controls. Full visual review, all-state screenshot parity, and Settings open/close runtime checks remain **NOT RUN**.
- All runtime samples used grouped topology and recorded three tracked HWNDs. Separate topology, expected five-window topology, and grouped-vs-separate RAM/behavior comparison are **NOT RUN**.

### HWND, subclass, input and z-order

- Short grouped reports recorded three valid/visible HWNDs and topmost status. Reports also captured previous HWND z-order handles. This is a sampled observation; z-order above a borderless game was **NOT TESTED**.
- Before the latest source correction, style reports read back `0x40118` at startup, after hide/show, resize and move. `WS_EX_NOACTIVATE` was missing after those transitions despite the startup bit assertion, so the original runtime evidence does **not** pass style persistence. Source now reapplies the preserved extended style bits after each transition and records separate per-transition checks, but this change still needs runtime verification. Settings remains a normal interactive window.
- Same-thread subclass installation reported success on grouped HWNDs. `WM_NCHITTEST` counts were observed; no click was sent. `WM_MOUSEACTIVATE`, interactive-control input, foreground preservation and removal-before-destroy under an actual close interaction remain **NOT VERIFIED**.
- Cross-process click-through and layered-window alpha-zero hit testing are **NOT RUN**. `HTTRANSPARENT` observations are not treated as cross-process evidence. The benign test-window script is available at `poc/batch-01/scripts/start-test-window.ps1`.
- DWM blur/backdrop was not run; the optional code path calls `DwmSetWindowAttribute` with `DWMWA_SYSTEMBACKDROP_TYPE` (attribute 38) and `DWMSBT_MAINWINDOW` (value 2). Its visual result, transparent-margin effect, rectangular artifacts and alpha hit-testing impact are **NOT AVAILABLE**. The tinted rounded background remains the only material mode evaluated. Saved PNGs do not establish transparency outside every hover envelope or absence of artifacts on the live desktop.

### Resource sampler and benchmarks

The 5-second samples are screening data only, not acceptance benchmarks. The sampler recorded two process IDs per run, but the run record did not preserve the second process name/path; process-tree attribution therefore needs review. It recorded short samples for private working set, private bytes, CPU, GPU memory where exposed, handles, process count and HWND count. Slint frame/render timing was **NOT AVAILABLE**.

| Renderer | Private working set min / median / p95 / max | Private bytes max | GPU dedicated / shared max | Short-sample note |
|---|---:|---:|---|---|
| Software | 3,690,496 / 3,747,840 / 3,780,608 / 3,780,608 bytes | 6,377,472 bytes | NOT AVAILABLE | Within 100 MB in this short, provisional sample |
| Skia Software | 4,165,632 / 4,210,688 / 4,767,744 / 4,767,744 bytes | 6,782,976 bytes | NOT AVAILABLE | Within 100 MB in this short, provisional sample |
| Skia GPU | 271,888,384 / 273,747,968 / 281,370,624 / 281,370,624 bytes | 479,911,936 bytes | 162,304,000 / 243,417,088 bytes | Exceeded the 100,000,000-byte private-working-set ceiling in short samples |
| FemtoVG | 60,620,800 / 63,488,000 / 116,645,888 / 116,645,888 bytes | 151,318,528 bytes | 16,609,280 / 22,257,664 bytes | p95/max exceeded the 100,000,000-byte ceiling in short samples |

GPU counters were available for Skia GPU and FemtoVG, and unavailable for Software/Skia Software. Per-scenario raw CSV and min/median/p95/max summaries are preserved under `artifacts/batch-01/renderer-screening/`; `artifacts/batch-01/resource-screening-aggregate.json` aggregates the short samples by renderer. The sampler's first CPU interval used a zero baseline and produced impossible spikes; the sampler source has now been corrected to baseline at attachment, but the old CPU samples are **INVALID** and must not be used. This code correction was not run against a new POC process. Because the unidentified second process and short duration affect attribution, do not claim stable resource compliance. The Skia GPU and FemtoVG sampled working sets are nevertheless explicit investigation blockers.

Required 5-minute per-renderer idle/hover/all runs, 5-minute grouped/separate topology scenarios (idle/maximum hover/all surfaces/Settings), and the 30-minute soak are **NOT RUN**. No renderer is selected provisionally from these incomplete resource and interaction results.

## Open checks and next gate

- Review this report and the preserved JSON/CSV/PNG/log artifacts.
- Verify style read-back after the latest reapplication change without repeated disruptive launches.
- Identify the second process in sampler records; rerun a corrected resource sampler long enough to produce defensible min/median/p95/max CPU and memory values.
- Review Dock hover visually with a live pointer; test Settings and all states.
- Test focus and input behavior, benign cross-process click-through, transparent hit testing, z-order over a borderless game, monitor unplug/replug, and perceived animation quality. These manual checks remain **NOT RUN**.
- Consider the 100 MB working-set results for Skia GPU and FemtoVG before any later runtime benchmark. No WGPU build was attempted; it remains optional.

No production renderer, grouping, blur mode, custom platform adapter or architecture decision is selected. Technical Review and Product Owner Acceptance are still required; POC-01B must not start before both.
