param([string]$TargetDirectory = 'D:\adaptive-desktop-batch-01-shared-target',[double]$MinimumFreeGB = 12)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path (Join-Path $PSScriptRoot '..\..\..')).Path
$repo = Join-Path $root 'poc\batch-01'
$fixed = Get-CimInstance Win32_LogicalDisk -Filter 'DriveType=3'
$driveId = [IO.Path]::GetPathRoot($TargetDirectory).TrimEnd('\')
$targetDisk = $fixed | Where-Object DeviceID -eq $driveId
if (-not $targetDisk) { throw "Target volume $driveId is not a fixed local drive." }
if ([math]::Round($targetDisk.FreeSpace/1GB,2) -lt $MinimumFreeGB) { throw "Stopped before build: $driveId has $([math]::Round($targetDisk.FreeSpace/1GB,2)) GB free; require at least $MinimumFreeGB GB." }
$vcvars = 'D:\Visual Studio 2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat'
if (-not (Test-Path -LiteralPath $vcvars)) { throw "MSVC environment script not found: $vcvars" }
$devEnv = & $env:ComSpec /d /c ('call "' + $vcvars + '" >nul && set')
foreach ($entry in $devEnv) { if ($entry -match '^([^=]+)=(.*)$' -and $Matches[1] -notmatch '^=') { [Environment]::SetEnvironmentVariable($Matches[1],$Matches[2],'Process') } }
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
$env:CARGO_TARGET_DIR = $TargetDirectory
$env:CARGO_INCREMENTAL = '0'
$runId = (Get-Date).ToUniversalTime().ToString('yyyyMMddTHHmmssZ')
$artifactRoot = Join-Path $root "artifacts\batch-01\review-fix-binaries\$runId"
$logsDirectory = Join-Path $root "artifacts\batch-01\review-fix-build-logs\$runId"
if ((Test-Path -LiteralPath $artifactRoot) -or (Test-Path -LiteralPath $logsDirectory)) { throw "Run output already exists; refusing overwrite: $runId" }
New-Item -ItemType Directory -Path $artifactRoot,$logsDirectory | Out-Null
$matrix = @(
    @{Name='software'; Feature='renderer-software'},
    @{Name='skia-software'; Feature='renderer-skia-software'},
    @{Name='skia-gpu'; Feature='renderer-skia'},
    @{Name='femtovg'; Feature='renderer-femtovg'}
)
$gpu = @(Get-CimInstance Win32_VideoController -ErrorAction SilentlyContinue | Select-Object Name,DriverVersion,VideoProcessor,AdapterRAM)
$results = [System.Collections.Generic.List[object]]::new()
foreach ($item in $matrix) {
    $disk = Get-CimInstance Win32_LogicalDisk -Filter "DeviceID='$driveId'"
    $free = [math]::Round($disk.FreeSpace/1GB,2)
    if ($free -lt $MinimumFreeGB) { $results.Add([pscustomobject]@{Renderer=$item.Name;Status='BLOCKED';FreeGBBefore=$free;RequiredGB=$MinimumFreeGB}); break }
    $artifactDir = Join-Path $artifactRoot $item.Name
    New-Item -ItemType Directory -Path $artifactDir | Out-Null
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $buildLog = Join-Path $logsDirectory "$($item.Name).log"
    $manifest = Join-Path $repo 'Cargo.toml'
    $buildCommand = 'cargo build --locked --release --manifest-path "' + $manifest + '" --no-default-features --features ' + $item.Feature + ' > "' + $buildLog + '" 2>&1'
    & $env:ComSpec /d /c $buildCommand
    $code = $LASTEXITCODE
    $clock.Stop()
    if (Test-Path $buildLog) { Get-Content $buildLog | ForEach-Object { Write-Host $_ } }
    $builtExe = Join-Path $TargetDirectory 'release\adaptive-desktop-batch-01-poc.exe'
    $copiedExe = Join-Path $artifactDir 'adaptive-desktop-batch-01-poc.exe'
    if ($code -eq 0 -and (Test-Path -LiteralPath $builtExe)) {
        Copy-Item -LiteralPath $builtExe -Destination $copiedExe
        $file = Get-Item -LiteralPath $copiedExe
        $hash = (Get-FileHash -LiteralPath $copiedExe -Algorithm SHA256).Hash.ToLowerInvariant()
        $meta = [pscustomobject]@{Renderer=$item.Name;CargoFeature=$item.Feature;Executable=$copiedExe;Sha256=$hash;Length=$file.Length;LastWriteTimeUtc=$file.LastWriteTimeUtc.ToString('o');BuildSeconds=[math]::Round($clock.Elapsed.TotalSeconds,2);TargetDirectory=$TargetDirectory;SlintVersion='1.19.1';GpuAdapters=$gpu;BuildLog=$buildLog;RuntimeRenderer='NOT RUN: GUI launch prohibited by review-fix instructions'}
        $meta | ConvertTo-Json -Depth 6 | Set-Content -Encoding utf8 (Join-Path $artifactDir 'build-metadata.json')
        $results.Add([pscustomobject]@{Renderer=$item.Name;CargoFeature=$item.Feature;Status='BUILD PASS';ExitCode=0;BuildSeconds=$meta.BuildSeconds;FreeGBBefore=$free;Executable=$copiedExe;Sha256=$hash;Length=$file.Length;BuildLog=$buildLog})
    } else {
        $results.Add([pscustomobject]@{Renderer=$item.Name;CargoFeature=$item.Feature;Status='BUILD FAILED';ExitCode=$code;BuildSeconds=[math]::Round($clock.Elapsed.TotalSeconds,2);FreeGBBefore=$free;BuildLog=$buildLog})
    }
}
$results | ConvertTo-Json -Depth 6 | Set-Content -Encoding utf8 (Join-Path $artifactRoot 'renderer-build-matrix.json')
$results | Format-Table Renderer,Status,BuildSeconds,ExitCode -AutoSize
if ($results.Where({$_.Status -ne 'BUILD PASS'}).Count -gt 0) { exit 1 }

