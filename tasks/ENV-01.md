# ENV-01 - Windows environment readiness only

Copy this task into Codex from the project root.

Read `AGENTS.md`, `README.md`, docs/01-PRD.md through
docs/10-POC-TECHNICAL-GATES.md and this task. Execute ENV-01 only. Do
not start POCs, create production UI, add Slint dependencies, create
Sparse Package, register certificates, change OS/display/audio settings,
create a remote, commit or push. Ask before installs or privileged
actions.

## Goal

Establish a verified Windows 11 x64 MSVC Rust environment and record the
user’s real dual-monitor and audio endpoint setup.

## Work

1.  Inspect project folder and Git status, if applicable. Do not
    overwrite existing files or repositories.
2.  Verify Windows host (not WSL), current user rights, OS build, CPU,
    GPU/driver and RAM.
3.  Verify Git, rustup, Rust host/target, Cargo, rustfmt, Clippy, MSVC
    x64 tools and Windows SDK. Record exact versions and missing
    prerequisites. Do not install without PO approval.
4.  Ask the PO to confirm/record the real HD primary and 2K secondary
    monitor: resolution, scaling, refresh, arrangement and primary flag.
    Do not change settings.
5.  Inspect Settings \> System \> Sound or read-only endpoint
    enumeration. Record laptop speaker and Bluetooth headset endpoints,
    endpoint state, and whether Bluetooth Stereo/Hands-Free are
    distinct. Do not switch devices. Do not save serial numbers or
    unnecessary identifiers.
6.  Run the disposable native Rust release smoke test from
    docs/06-ENVIRONMENT.md in a unique temporary folder. Record every
    command and exit code.
7.  Create `docs/ENV-01-REPORT.md` with actual versions, observations,
    display topology, audio endpoint summary, tests, missing
    prerequisites, actions taken and blockers.
8.  Update CHANGELOG only with verified work.

## Exit criteria

- Windows x64 MSVC toolchain and SDK are evidenced by successful release
  smoke executable, format, Clippy and tests.
- Both monitors and primary status are verified or clearly marked PO
  action required.
- Speaker and Bluetooth endpoint observations are recorded;
  Stereo/Hands-Free classification can remain unresolved until POC-02A.
- No product source, renderer dependency, package identity, certificate
  or global OS setting is changed.
- Report status TECHNICAL REVIEW PENDING or BLOCKED. Await review before
  POC-01A.
