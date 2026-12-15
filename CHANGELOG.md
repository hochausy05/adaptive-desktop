# Changelog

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
