# Adaptive Minimal Desktop

**Technical baseline v1.2 \| 2026-12-15 \| ENV-01 ACCEPTED \| READY FOR POC-01A**

Working title only. This is a documentation starter kit for a personal
Windows 11 native Rust desktop companion, not a compiled application.
The product owner (PO) approves scope and real-machine acceptance; Codex
implements one approved task at a time; technical review precedes
acceptance and commits.

## Start here

1.  Read `AGENTS.md`, `docs/01-PRD.md`, `docs/02-UI-UX.md`,
    `docs/03-ARCHITECTURE.md`, `docs/04-ROADMAP.md`, and
    `docs/05-ACCEPTANCE.md`.
2.  Read `docs/09-PERSONALIZATION.md` for independent Dock/Island
    customization and `docs/10-POC-TECHNICAL-GATES.md` for the new risk
    controls.
3.  Review `docs/ENV-01-REPORT.md`. ENV-01 is accepted; consult
    `docs/06-ENVIRONMENT.md` for the recorded host and toolchain details.
4.  The project is ready for POC-01A. Read `tasks/POC-01A.md` and run
    only that task when it is authorized; keep its technical and manual
    acceptance gates in scope.
5.  After POC-01A, continue with the remaining POC tasks in roadmap
    dependency order. Do not implement the production UI before the
    renderer, input, display, audio, notification, and windowing gates
    are understood.
6.  Use `docs/11-BATCH-PLAN.md` to see how roadmap tasks are grouped
    into delivery batches. The plan preserves the task dependencies and
    acceptance gates in `docs/04-ROADMAP.md`.

## Product summary

The desktop companion has four visual components:

- **Control Orb:** one circular gear at the top-left of the top-surface
  host; opens Personalization Hub.
- **Dynamic Island:** one top-center activity capsule for media,
  OS-exposed notifications and transient system feedback.
- **System Hub:** one top-right status/control cluster for date/time,
  network, battery and audio.
- **Floating Dock:** one bottom-centered Dock on each eligible monitor.

The HD monitor is Windows primary and is mainly used for games. The 2K
monitor is mainly used for programming and video. Control Orb, Island
and Hub form one logical group: normally on the primary HD monitor,
migrating together to the free 2K monitor when the primary is occupied
by fullscreen/borderless gameplay or video. They never duplicate. If
both monitors are occupied, the group hides. Dock behavior is per
monitor.

Ordinary apps and launchers use one common centered layout, initially
72% linear screen scale and approximately 16:9, constrained by a
measured safe envelope. Games are never resized. Fixed-size launchers
are centered at their legal size instead of being forced to resize.

## Technical v1.2 changes

- Slint is the preferred UI framework candidate, not an unconditional
  production decision. POC-01A must compare software, Skia software,
  Skia GPU and FemtoVG options available in the pinned Slint build.
- POC-01A must compare five independent overlay windows against a
  grouped top host plus per-monitor Docks. The preferred design is one
  top host HWND for Orb/Island/Hub plus two Dock HWNDs; retain separate
  top HWNDs if hit-testing, focus, z-order or renderer constraints make
  grouping unreliable.
- POC-01A must test Winit/Win32 window-style integration,
  non-activation, click-through, Dock hover overhang, tint versus blur,
  and a minimal screenshot/JSON harness.
- CPU/GPU are measured and kept reasonable, but are not strict hard
  caps. The hard resource limit remains total app-owned private resident
  working set \<=100,000,000 bytes; optimization target \<=50,000,000
  bytes. No unnecessary idle polling or rendering.
- Sparse Package is the preferred notification identity experiment.
  Per-user certificate trust is preferred; machine-wide trust/admin is
  not required for the normal app runtime.
- Audio endpoint enumeration filters active render endpoints, classifies
  Bluetooth Stereo versus Hands-Free carefully, switches only through an
  isolated adapter, then reads back the actual default endpoint and
  endpoint volume.
- Window placement waits for a stable window after show/restore events.
  It never fights a launcher that restores its own geometry or refuses
  resizing.

## Document index

| File                           | Purpose                                                 |
|--------------------------------|---------------------------------------------------------|
| README.md                      | Start here and project summary                          |
| AGENTS.md                      | Permanent Codex instructions and engineering guardrails |
| docs/01-PRD.md                 | Scope, user flows, explicit non-goals                   |
| docs/02-UI-UX.md               | Design geometry, surfaces and interactions              |
| docs/03-ARCHITECTURE.md        | Rust/Slint/Win32 design and adapters                    |
| docs/04-ROADMAP.md             | Dependency-ordered implementation plan                  |
| docs/05-ACCEPTANCE.md          | Functional, visual, recovery and performance tests      |
| docs/06-ENVIRONMENT.md         | Windows toolchain and setup                             |
| docs/07-DECISIONS.md           | Accepted decisions and unresolved gates                 |
| docs/08-SOURCES.md             | Official technical references                           |
| docs/09-PERSONALIZATION.md     | Independent component customization contract            |
| docs/10-POC-TECHNICAL-GATES.md | Detailed five-risk mitigation and POC requirements      |
| docs/11-BATCH-PLAN.md          | Batch grouping, dependencies and acceptance gates       |
| docs/ENV-01-REPORT.md          | Accepted Windows environment and hardware verification  |
| tasks/ENV-01.md                | First Codex task                                        |
| tasks/POC-01A.md               | Renderer, overlay, hit-test and harness POC             |
| tasks/POC-01B.md               | Dual-monitor and fullscreen POC                         |
| tasks/POC-02A.md               | Audio endpoint and switching POC                        |
| tasks/POC-02B.md               | Media and notification identity POC                     |
| tasks/POC-WINDOW-01.md         | Window settling and geometry POC                        |
| CHANGELOG.md                   | Document and project changes                            |
| MANIFEST-SHA256.md             | SHA-256 checksums for Markdown files                    |

## Quick start for the product owner (Vietnamese)

Bản v1.2 thay thế bộ tài liệu v1.1. Chỉ giải nén vào thư mục dự án mới
hoặc cập nhật tài liệu sau khi sao lưu; không ghi đè code đang phát
triển.

- Bố cục sản phẩm không đổi: Control Orb trên trái, Dynamic Island ở
  giữa, System Hub trên phải, Floating Dock dưới màn hình.
- Dock và Island có cài đặt độc lập về kích thước, màu sắc, độ trong
  suốt và hiệu ứng; Personalization Hub có live preview, Apply/Cancel và
  reset riêng.
- Thiết kế đa màn hình: HD là primary; 2K là secondary. Chỉ có một bộ
  Orb/Island/Hub và bộ này di chuyển đồng bộ. Dock riêng mỗi màn hình.
- Cửa sổ thông thường: một quy chuẩn chung, 72% linear scale, ưu tiên
  16:9, căn giữa và chừa safe area. Riot/League/Delta Force launchers
  được xử lý theo khả năng resize thực tế; gameplay giữ nguyên.
- Âm thanh: loa laptop và tai nghe Bluetooth là hai thiết bị ưa thích.
  Chỉ dùng endpoint đang active; ưu tiên Bluetooth Stereo, tránh tự chọn
  Hands-Free; đọc lại trạng thái sau khi chuyển.
- RAM tối đa 100 MB cho toàn bộ tiến trình do app sở hữu; mục tiêu tối
  ưu 50 MB. CPU/GPU được đo và giữ hợp lý, không đặt giới hạn cứng gây
  giảm chất lượng.
- TFT vẫn là thử nghiệm tùy chọn, mặc định tắt và không được phép vượt
  qua chính sách của Riot.
- ENV-01 đã được nghiệm thu; báo cáo môi trường nằm tại
  `docs/ENV-01-REPORT.md`. Bước tiếp theo là POC-01A theo roadmap.
- Chưa có POC hay benchmark Windows nào được thực hiện; không bắt đầu
  POC tiếp theo khi chưa được giao task đó.
