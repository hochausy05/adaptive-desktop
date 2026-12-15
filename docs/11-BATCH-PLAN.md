# Delivery batch plan

Status: planning and workflow guide. This document groups existing task
IDs from `docs/04-ROADMAP.md`; it does not replace task specifications,
change product scope, or approve implementation. Execute one approved
task at a time. Each batch requires Technical Review and Product Owner
Acceptance before dependent work proceeds.

## Batch overview

| Batch | Name | Depends on | Main deliverables |
|---|---|---|---|
| BATCH-00 | Repository & Documentation | None | Repository/workflow baseline, accepted ENV-01, controlled project documentation |
| BATCH-01 | Overlay & Display Foundation | BATCH-00 | Renderer/window POC and real dual-display behavior evidence |
| BATCH-02 | System Integration | BATCH-00 | Audio, media and notification capability POCs |
| BATCH-03 | Window & Shell Management | BATCH-01 | Window placement and native shell coexistence/recovery POCs |
| BATCH-04 | UI Design Approval | BATCH-01, BATCH-02, BATCH-03 | PO-approved UI and interaction specification |
| BATCH-05 | Application Core & Overlay Components | BATCH-04 | Core runtime, display, Dock, Hub and base Island implementation |
| BATCH-06 | System & Activity Integration | BATCH-02, BATCH-05 | Audio switching, media, notifications and integrated activity flows |
| BATCH-07 | Settings & Personalization | BATCH-06 | On-demand Settings, independent appearance controls and persistence |
| BATCH-08 | QA & Optimization | BATCH-07 | Acceptance evidence, performance profile and optimization |
| BATCH-09 | Release & Packaging | BATCH-08 | Per-user/portable release package, recovery and release documentation |

BATCH-02 can proceed after BATCH-00 independently of BATCH-01 where its
own device, permission and identity prerequisites are available. TFT-POC
is optional, disabled by default and outside the critical path; it still
requires separate PO approval and verified policy permission.

## Batch details

### BATCH-00 — Repository & Documentation

**Dependencies:** None.

**Scope:** Repository and contributor workflow conventions; baseline
project documentation; ENV-01 host/toolchain/display/audio inventory;
documentation consistency and SHA-256 manifest maintenance. Existing
completed work includes ENV-01 and documentation cleanup. Workflow
standardization remains subject to review of this batch plan and
`AGENTS.md` changes.

**Acceptance conditions:** ENV-01 is accepted with Windows MSVC/SDK and
release smoke evidence; display topology/scaling is recorded; the
Bluetooth classification is explicitly deferred to POC-02A; repository
workflow rules are documented; markdown links and manifest entries are
consistent; no application implementation is included in this batch.

### BATCH-01 — Overlay & Display Foundation

**Dependencies:** BATCH-00 accepted.

**Scope:** `POC-01A` renderer, HWND topology, styles, input/focus,
click-through, Dock material and harness comparisons; `POC-01B` actual
HD/2K occupancy, fullscreen detection, migration and hotplug. Keep
renderer and HWND choices conditional on measured POC results.

**Acceptance conditions:** POC reports include exact build/features and
scenario/resource evidence; grouped and separate HWND approaches are
compared; focus, hit-testing, z-order, DPI and display recovery gates
are reported; mandatory PO manual tests are marked PASS/FAIL/NOT RUN;
any architecture selection is recorded through a reviewed ADR. No
renderer is selected by this plan alone.

### BATCH-02 — System Integration

**Dependencies:** BATCH-00 accepted. May run in parallel with BATCH-01
when each POC's prerequisites are met.

**Scope:** `POC-02A` active render endpoint discovery, Bluetooth
Stereo/Hands-Free classification, switch adapter and read-back;
`POC-02B` media-session exposure and notification identity, capability,
consent and stable staging experiments. Package/certificate actions
remain subject to the approval requirements in `AGENTS.md` and task
specifications.

**Acceptance conditions:** Audio POC verifies the intended endpoint and
volume read-back after switching, or records a concrete blocker and
PO-approved fallback; communications role is unchanged unless opted
into. Media/notification evidence records available, denied and
unsupported cases; native Windows notifications remain available on
failure; no scraping or permission bypass is introduced.

### BATCH-03 — Window & Shell Management

**Dependencies:** BATCH-00 and BATCH-01 accepted.

**Scope:** `POC-WINDOW-01` stable-window detection, settling and one-shot
layout behavior; `POC-03` taskbar coexistence, fullscreen behavior,
application exit and recovery.

**Acceptance conditions:** Eligible app and launcher observations show
stable geometry handling without retry loops; fixed-size/refused resize
cases are recorded; manual moves and maximize are respected; the native
taskbar, Start and recovery paths remain usable; no shell patching is
used.

### BATCH-04 — UI Design Approval

**Dependencies:** BATCH-01, BATCH-02 and BATCH-03 accepted.

**Scope:** `UI-01` final interaction and visual specification for Orb,
Island, Hub, Dock, Settings, safe areas, display handoff and fallbacks.

**Acceptance conditions:** PO reviews and approves real-size concepts,
states, colors, motion, appearance controls, DPI layouts, safe bounds
and fallback behavior. Open technical gates are reflected in the
design. This approval does not itself authorize application
implementation beyond the next approved task.

### BATCH-05 — Application Core & Overlay Components

**Dependencies:** BATCH-04 accepted; required renderer, display and
windowing POC evidence accepted.

**Scope:** `CORE-01`, `DISPLAY-01`, `WINDOW-01`, `DOCK-01`, `DOCK-02`,
`HUB-01` and `ISLAND-01`: typed core state/configuration, diagnostics,
display/window foundations, base overlay surfaces and component state.

**Acceptance conditions:** Release build and task-level tests pass;
configuration validation/migration and lifecycle behavior meet
`CORE-01`; multi-display, window override and surface requirements pass
their task gates; product behavior remains within the approved PRD and
architecture.

### BATCH-06 — System & Activity Integration

**Dependencies:** BATCH-02 and BATCH-05 accepted.

**Scope:** `AUDIO-01`, `ISLAND-02` and `ISLAND-03`: endpoint switching
and volume read-back, real supported media/notification inputs, and
combined activity/audio/fullscreen flows.

**Acceptance conditions:** Actual endpoint switching is verified, or
the task documents an approved fallback; media controls expose only
supported actions; notifications honor OS capability/consent and
privacy behavior; concurrent activity and handoff flows pass their
task-level evidence requirements.

### BATCH-07 — Settings & Personalization

**Dependencies:** BATCH-06 accepted and required component tasks in
BATCH-05 accepted.

**Scope:** `SETTINGS-01`: Control Orb entry, on-demand Personalization
Hub, independent Dock/Island appearance, themes, pins, hotkeys,
preference editing, preview, Apply/Cancel/Reset and persistence.

**Acceptance conditions:** Draft changes are isolated until Apply;
Cancel restores committed settings; resets affect the intended scope;
validation, safe geometry, atomic persistence and recovery pass task
criteria; repeated Settings open/close is included in resource checks.

### BATCH-08 — QA & Optimization

**Dependencies:** BATCH-07 accepted.

**Scope:** `QA-01` core functional, visual, display, DPI, soak and
recovery acceptance; `OPT-01` release profiling and optimization.

**Acceptance conditions:** Acceptance scenarios are recorded as
PASS/FAIL/NOT RUN with runtime evidence; manual-only PO checks are
completed or explicitly left NOT RUN; total app-owned private resident
working set stays at or below 100,000,000 bytes in recorded acceptance
samples and optimization targets are reported; CPU/GPU and game impact
are measured under the existing acceptance protocol.

### BATCH-09 — Release & Packaging

**Dependencies:** BATCH-08 accepted.

**Scope:** `PACK-01` release packaging, stable staging/ExternalLocation,
per-user install or portable deployment, Sparse Package identity where
approved, uninstall and recovery documentation.

**Acceptance conditions:** Clean install/upgrade/uninstall and recovery
are demonstrated; package identity, signatures, permissions and stable
paths are verified where applicable; normal runtime is unelevated; no
certificate trust or package registration occurs without required PO
approval. Release/publishing still requires explicit authorization.

## Change control

The task dependencies and acceptance criteria in `docs/04-ROADMAP.md`
and individual task files remain authoritative. If batching reveals a
dependency conflict, stop and propose a documented change for Technical
Review and PO approval; do not silently change scope, architecture,
roadmap dependencies or product requirements.
