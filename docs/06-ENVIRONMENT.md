# Windows development environment v1.2

Use the Windows host, not WSL, for native UI and integration
verification. Install only missing prerequisites. No requirement for
CUDA, Python, Node.js, Docker, Electron, Tauri, a database or a
background service.

## 1. Read-only environment inventory (PowerShell, normal user)

``` powershell
Get-CimInstance Win32_OperatingSystem | Select-Object Caption, Version, BuildNumber
Get-CimInstance Win32_Processor | Select-Object Name, NumberOfLogicalProcessors
Get-CimInstance Win32_ComputerSystem | Select-Object TotalPhysicalMemory
Get-CimInstance Win32_VideoController | Select-Object Name, DriverVersion
Get-Command git, rustup, rustc, cargo, code -ErrorAction SilentlyContinue
```

In Settings \> System \> Display, record actual resolution, scaling,
refresh and arrangement of each monitor; confirm which is primary. Do
not change display settings. In Settings \> System \> Sound, record the
laptop speaker and Bluetooth headset endpoint names/states and whether
Stereo and Hands-Free endpoints appear separately. Do not switch devices
without the user’s action. Do not record serial numbers or unnecessary
identifiers.

## 2. MSVC and Windows SDK

If missing, install Visual Studio Build Tools with **Desktop development
with C++**, MSVC x64/x86 tools and a Windows 10/11 SDK. Full Visual
Studio IDE is unnecessary. Reuse compatible existing tools. If an
installer needs elevation, obtain PO approval. Do not run the app as
Administrator.

Official guide:
https://learn.microsoft.com/en-us/windows/dev-environment/rust/setup

## 3. Rust stable MSVC

If rustup is absent:

``` powershell
winget install --id Rustlang.Rustup --exact
```

Then open a new PowerShell:

``` powershell
rustup toolchain install stable-x86_64-pc-windows-msvc
rustup default stable-x86_64-pc-windows-msvc
rustup component add rustfmt clippy
rustup show
rustc -Vv
cargo -V
```

If the user does not want to change the global default, use explicit
toolchain commands or a repo override after approval. Record actual
versions before pinning. Slint version and features are selected after
POC-01A, not guessed during ENV-01.

## 4. Git, editor and Codex

If Git is missing, install from https://git-scm.com/downloads/win or:

``` powershell
winget install --id Git.Git --exact
```

VS Code is optional. Rust Analyzer is optional if using VS Code:

``` powershell
code --install-extension rust-lang.rust-analyzer
```

Open the project folder in Codex. Do not expose API tokens or
credentials in logs.

## 5. Release smoke test

Use a fresh temporary folder, not the project repository. If the path
already exists, choose another; do not delete user files.

``` powershell
$smoke = Join-Path $env:TEMP ("adaptive-rust-smoke-" + [guid]::NewGuid())
cargo new --bin --vcs none --name adaptive-smoke $smoke
if ($LASTEXITCODE -ne 0) { throw "cargo new failed" }
Push-Location $smoke
try {
    cargo fmt --all -- --check
    if ($LASTEXITCODE -ne 0) { throw "format check failed" }
    cargo clippy --all-targets -- -D warnings
    if ($LASTEXITCODE -ne 0) { throw "clippy failed" }
    cargo test
    if ($LASTEXITCODE -ne 0) { throw "tests failed" }
    cargo build --release
    if ($LASTEXITCODE -ne 0) { throw "release build failed" }
    .\target\release\adaptive-smoke.exe
    if ($LASTEXITCODE -ne 0) { throw "smoke executable failed" }
} finally { Pop-Location }
```

This validates Rust/MSVC, not product functionality. Record commands and
exit codes.

## 6. Sparse Package prerequisites (not part of ENV-01)

Do not create/register the identity package during ENV-01. POC-02B owns
this. - Use a stable external staging folder,
e.g. `D:\AdaptiveDesktop\staging`, for both Debug and Release
executables. - The identity package must be signed. For local
development, keep the private `.pfx` outside Git and import only the
public `.cer` into `Cert:\CurrentUser\TrustedPeople` where applicable. -
Per-user certificate trust/registration is preferred. Machine-wide
certificate trust uses `LocalMachine` and requires elevation; it is not
needed for normal app runtime. - A fixed staging directory means
switching Debug/Release does not change the package ExternalLocation. A
script copies the selected executable into staging. Re-register only
when package identity, manifest or external location requires it. -
Obtain PO approval before trusting certificates, registering/removing
packages or running elevated setup. The application itself remains a
normal user process.

Microsoft reference:
https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/grant-identity-to-nonpackaged-apps

## 7. Project directory

Suggested: `D:\AdaptiveDesktop`. Extract this v1.2 kit into a new
directory. Do not overwrite an existing repository or project.
Initialize Git only after confirming no existing/nested repo. No remote,
commit or push until the user approves.
