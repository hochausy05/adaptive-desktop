# ENV-01 environment report

Status: **ACCEPTED**  
Date: 2026-12-15 (Asia/Saigon)  
Scope: read-only host, hardware, display and audio inventory. No app source or dependency was added. No OS, display or audio setting was changed.

## Summary

- Host is Windows 11 Home Single Language x64, build 26200; this is a native Windows host, not WSL.
- Git is available. The PO has since supplied verified Rust, MSVC and Windows SDK versions; the SDK was installed through Visual Studio Build Tools. The disposable Rust release smoke test and its format, Clippy and test checks all passed.
- Two external displays are in use: AOC 24G50Z Full HD (1920x1080, 240 Hz, Scale 100%) is primary; AOC Q24G2 2K (2560x1440, 165 Hz, Scale 100%) is secondary to its left. The built-in laptop display is disabled. The PO confirmed the display topology and scaling.
- Laptop speakers are identified as Realtek Speakers. The Bluetooth headset was disconnected during inspection, so Stereo/Hands-Free separation remains unverified for POC-02A. No audio device was switched.
- The release smoke test, formatter, Clippy, tests and executable all passed according to the PO-supplied results. The PO accepted ENV-01; Bluetooth Stereo/Hands-Free classification is deferred to POC-02A and is not an ENV-01 blocker.

## Host and hardware

| Item | Observed |
|---|---|
| OS | Microsoft Windows 11 Home Single Language, 10.0.26200, build 26200, 64-bit |
| PowerShell | 5.1.26100.9168 |
| Host model | Lenovo 82RB |
| CPU | 12th Gen Intel Core i5-12500H; 12 cores, 16 logical processors |
| Physical RAM | 16 GB (prior WMI inventory: 16,890,978,304 bytes, about 16.89 GB decimal / 15.74 GiB) |
| GPU 1 | Intel Iris Xe Graphics; driver 32.0.101.7084; reported adapter memory 2,147,479,552 bytes |
| GPU 2 | NVIDIA GeForce RTX 3060 Laptop GPU; 6 GB VRAM per PO confirmation; prior WMI inventory reported adapter memory 4,293,918,720 bytes |
| Current mode reported by WMI | Intel 1920x1080; NVIDIA 2560x1440. Actual attached displays are enumerated below. |
| User/elevation context | `whoami /all` showed medium integrity. Administrators group is deny-only; this session was not elevated. |

## Development tools

| Tool | Result |
|---|---|
| Git | `git version 2.49.0.windows.1` |
| rustc | 1.100.1 |
| Cargo | 1.100.1 |
| rustfmt | 1.11.0 |
| Clippy | 0.1.100 |
| Rust target | `x86_64-pc-windows-msvc` |
| MSVC compiler | 19.52.37032 |
| MSVC linker | 14.52.37025 |
| MSVC architecture | `Hostx64\x64`; PO reports MSVC operates normally |
| Windows SDK | 10.0.26100.0; `WindowsSdkDir` confirmed; `rc.exe` operates normally |
| Toolchain source | Windows SDK installed via Visual Studio Build Tools, per PO confirmation |
| VS Code | `code.cmd` found at `C:\Users\hocha\AppData\Local\Programs\Microsoft VS Code\bin\code.cmd` (optional) |

These version and operational results were supplied as verified by the PO for this report update. No further install or configuration change was performed during this update.

## Displays

Enumerated using Windows Forms screen bounds and the current display mode. Coordinates use the virtual desktop origin.

| Device | EDID product/name | Primary | Resolution | Refresh | Bounds / inferred placement |
|---|---|---:|---:|---:|---|
| AOC 24G50Z | AOC 24G50Z; product B511 | Yes | 1920x1080 (Full HD) | 240 Hz | 100%; primary, right-hand display |
| AOC Q24G2 | AOC Q24G2; product B205 | No | 2560x1440 (2K) | 165 Hz | 100%; secondary, left of primary |

The internal BOE panel (product 0A2D) appeared in WMI, but no third active display was returned by Windows Forms. The PO confirms the built-in laptop display is disabled and not part of the active two-monitor setup. Windows Display Scaling is confirmed as 100% on both external displays. The screenshot shows display 3 as main and display 2 arranged to its left; the API geometry agrees. No display settings were changed.

## Audio endpoints

Read-only endpoint inventory (`Get-PnpDevice -Class AudioEndpoint`) returned:

| Endpoint label | Reported status | Observation |
|---|---|---|
| Speakers (Realtek(R) Audio) | OK | PO identifies this as the laptop speakers. |
| Q24G2 (NVIDIA High Definition Audio) | OK | Display audio endpoint. |
| 24G50Z (NVIDIA High Definition Audio) | OK | Display audio endpoint. |
| Bluetooth headset | Disconnected during inspection (PO confirmation) | Bluetooth Stereo/Hands-Free endpoint split not verified; defer classification to POC-02A. |
| External Microphone (Realtek(R) Audio) | Unknown | Capture endpoint, not a render target. |
| Microphone Array (Realtek(R) Audio) | OK | Capture endpoint. |

The Bluetooth headset was not connected at the time of inspection. **No separate Bluetooth Stereo and Hands-Free render pair was verified.** POC-02A should inspect endpoint properties/IDs after the headset is connected and obtain explicit classification. No serial numbers or endpoint IDs are recorded; no endpoint was switched and no volume was changed.

## Verification commands and results

Commands executed from the project root in a normal PowerShell session (read-only inventory):

```powershell
Get-CimInstance Win32_OperatingSystem | Select-Object Caption,Version,BuildNumber,OSArchitecture
Get-CimInstance Win32_Processor | Select-Object Name,NumberOfCores,NumberOfLogicalProcessors
Get-CimInstance Win32_ComputerSystem | Select-Object Manufacturer,Model,TotalPhysicalMemory
Get-CimInstance Win32_VideoController | Select-Object Name,DriverVersion,AdapterRAM,VideoModeDescription
Get-Command git,rustup,rustc,cargo,code,cl,link -ErrorAction SilentlyContinue
git --version
rustup show
rustc -Vv
cargo -V
Get-PnpDevice -Class AudioEndpoint
[System.Windows.Forms.Screen]::AllScreens
```

The Git version command exited 0. `git status --short --branch` and `git rev-parse --show-toplevel` both failed with `fatal: not a git repository`; this project directory is not inside a Git worktree.

The disposable release smoke test was run in a unique TEMP folder, according to the PO's verified results. The command sequence from `docs/06-ENVIRONMENT.md` and reported outcomes are:

| Command | Result |
|---|---|
| `cargo new --bin --vcs none --name adaptive-smoke <unique-temp-path>` | PASS; numeric exit code not separately supplied |
| `cargo fmt --all -- --check` | PASS; numeric exit code not separately supplied |
| `cargo clippy --all-targets -- -D warnings` | PASS; numeric exit code not separately supplied |
| `cargo test` | PASS (0 tests); numeric exit code not separately supplied |
| `cargo build --release` | PASS; numeric exit code not separately supplied |
| `target\release\adaptive-smoke.exe` | PASS; output `Hello, world!`; numeric exit code not separately supplied |

## Changes and blockers

- Updated this report and the changelog with the PO-supplied verified toolchain versions and successful smoke results.
- No application source, dependency, package, certificate, or project configuration was created or modified.
- No install, elevation, display/audio change, package registration, commit, or push was performed.
- **Deferred to POC-02A:** connect the Bluetooth headset and verify whether Stereo and Hands-Free are distinct active render endpoints. This is not an ENV-01 blocker. No further ENV-01 actions remain.

## Next gate

The PO confirmed the final display topology and scaling and accepted ENV-01. Rust/MSVC/Windows SDK, release smoke test, hardware inventory and display topology/scaling are PASS. Bluetooth Stereo/Hands-Free classification is deferred to POC-02A. POC-01A was not started as part of this task.
