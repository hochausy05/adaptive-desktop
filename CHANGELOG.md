# Changelog

## 2026-12-15 - POC-01A-REVIEW-FIX (Technical Review Pending)

- Corrected native interaction regions, same-thread subclass callback
  lifetime/reentrancy, style transition probes, DPI-based geometry,
  lazy Settings behavior, interactive Dock/Island/Hub scenes and renderer
  selection reporting. No production UI or architecture choice was made.
- Added a process-tree-aware resource sampler and changed runtime helpers
  to dry-run by default, one selected scenario at a time, with unique
  evidence paths. No GUI was launched by this review-fix.
- Final source checks passed: format, strict Clippy, 22 unit tests and
  default Release build. Software, Skia Software, Skia GPU and FemtoVG
  source-current single-feature Release builds passed; copied executable
  hashes match metadata under
  `artifacts/batch-01/review-fix-binaries/20261215T055245Z/`.
- Runtime renderer, click-through, focus, z-order, visuals, topology
  comparison, resource benchmarks and manual desktop checks remain NOT
  RUN. Preserved old evidence and kept POC-01B locked pending Technical
  Review and Product Owner Acceptance.

## 2026-12-15 - POC-01A Evidence Completion (Technical Review Pending)

- Audited fixed-drive space, Cargo caches, existing target and artifacts;
  preserved prior outputs and built sequentially with one shared target on
  D:. All four pinned Slint 1.19.1 Release renderer configurations built;
  copied binaries and per-renderer SHA-256/build metadata are preserved.
- Added representative Dock distance/magnification logic and UI states,
  explicit runtime renderer verification, same-thread RAII subclassing,
  style/z-order probes, process/resource sampling scripts, and 11 focused
  unit tests. No crate or application dependency was added.
- Rebuilt the latest source with all four single-renderer Release feature
  configurations after the final source fixes; all four builds passed.
- 24 five-second grouped renderer starts produced runtime reports and PNGs.
  They verified requested renderer startup, not full visual or benchmark
  acceptance. Process exit status was unavailable. The user observed the
  repeated visible launches; no further visible benchmark runs were made.
- Short samples exceeded the private-working-set ceiling for Skia GPU and
  FemtoVG. CPU sampling from these runs is invalid; process attribution,
  longer benchmarks, topology comparison, soak, pointer/input/focus,
  cross-process click-through, and manual checks remain incomplete.
- Updated the POC report, POC README, and provisional decision log. Kept
  status TECHNICAL REVIEW PENDING; no production renderer or architecture
  was selected, and POC-01B was not started.

## 2026-12-15 - BATCH-01 / POC-01A (Technical Review Pending)

- Added the isolated Slint 1.19.1/Winit POC under `poc/batch-01`, with
  grouped and separate top-surface windows, explicit renderer selection,
  mock UI, monitor-based Dock placement, HWND/style diagnostics, optional
  PNG snapshots and JSON runtime reports.
- Software Release build, strict Clippy, zero-test Cargo test run and a
  five-second grouped smoke launch passed. The smoke report recorded
  three visible HWNDs and 96 DPI; screenshots and JSON are in
  `artifacts/batch-01/smoke-software/`.
- Skia Software, Skia GPU and FemtoVG Release builds were blocked by F:
  drive exhaustion during the matrix. Five-minute screening and 30-minute
  soak tests, subclass/hit-test/click-through, blur and resource/GPU
  measurements remain NOT RUN. No production choices were made and
  POC-01B was not started.
- Added the POC report and provisional findings to the decisions log;
  regenerated the Markdown SHA-256 manifest. No files were committed.

## 2026-12-15 - BATCH-00B Development Workflow Standardization

- Standardized repository workflow in `AGENTS.md`: use `main` only, no
  secondary branches or pull requests, and no commit/push until both
  Technical Review and Product Owner Acceptance; force-push and history
  rewrite are prohibited.
- Added `docs/11-BATCH-PLAN.md` to group existing roadmap tasks without
  changing product requirements or technical architecture.
- Linked the batch plan from README and the roadmap; regenerated the
  Markdown SHA-256 manifest.

## 2026-12-15 - DOCUMENTATION-CLEANUP-01

- Updated README to record ENV-01 acceptance and readiness for POC-01A,
  and repaired inline component-list formatting.
- Reformatted POC-01A lists without changing their technical requirements.
- Regenerated the Markdown SHA-256 manifest, including the ENV-01 report
  and documenting that the manifest excludes itself.

## 2026-12-15 - ENV-01 accepted

- Recorded the PO's final confirmation: AOC 24G50Z Full HD primary and
  AOC Q24G2 2K secondary, both at 100% scaling; built-in laptop display
  disabled. Marked ENV-01 ACCEPTED. Bluetooth Stereo/Hands-Free
  classification remains deferred to POC-02A.

## 2026-12-15 - ENV-01 verification update

- Added PO-verified Rust 1.100.1, MSVC 19.52 and Windows SDK 10.0.26100.0
  details and passing release smoke results to `docs/ENV-01-REPORT.md`.
- Recorded the Bluetooth headset as disconnected during inspection;
  Stereo/Hands-Free classification remains for POC-02A. Display Scaling
  confirmation and technical review remain pending.

## 2026-12-15 - ENV-01 inventory

- Recorded Windows 11 hardware, dual-display topology, audio endpoint
  observations and missing Rust/MSVC/Windows SDK prerequisites in
  `docs/ENV-01-REPORT.md`. The release smoke test was blocked because
  Cargo is not installed; no installation or OS setting change was made.

## 2026-12-15 - Technical baseline v1.2

- Added POC-level renderer comparisons: Slint software, Skia software,
  Skia GPU and FemtoVG variants supported by the selected Slint version.
- Added comparison of five independent overlay windows versus one
  grouped top host plus two Dock windows; grouping remains conditional
  on hit-testing, focus and z-order results.
- Added Winit/Win32 HWND style and message-chain checks, same-thread
  subclassing guidance, alpha click-through testing and tint-first blur
  fallback.
- Added a minimal CLI demo/screenshot/JSON diagnostics harness;
  pixel-diff tooling deferred. Explicitly separated automated checks
  from mandatory manual focus/hover/z-order/hotplug tests.
- Added Sparse Package certificate trust, stable ExternalLocation
  staging and Debug/Release registration scripts to notification POC.
- Added active audio endpoint filtering, Bluetooth Stereo/Hands-Free
  classification, endpoint read-back and OS volume read-back.
- Added window settling/debounce, cloaking/visibility/stability checks,
  one-shot layout and fixed-size launcher exception handling.
- Kept product scope, dual-monitor behavior, independent Dock/Island
  customization, RAM ceiling \<=100 MB and optimization target \<=50 MB.
  CPU/GPU remain monitored and reasonable, not arbitrary hard caps.
- Supersedes v1.1 documentation. READY FOR ENV-01; no POC, build,
  installation or runtime benchmark performed.

## 2026-12-15 - Documentation baseline v1.1

- Added Control Orb, native Personalization Hub and independent
  Dock/Island customization contract.

## 2026-12-15 - Documentation baseline v1.0

- Captured personal Windows 11 product scope, initial UI, multi-monitor
  behavior, audio switching and optional TFT boundary.
