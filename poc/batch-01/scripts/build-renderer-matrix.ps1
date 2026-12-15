param([string]$TargetDirectory = 'D:\adaptive-desktop-batch-01-shared-target',[double]$MinimumFreeGB = 12)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path (Join-Path $PSScriptRoot '..\..\..')).Path
$fixed = Get-CimInstance Win32_LogicalDisk -Filter 'DriveType=3'
$destDrive = [IO.Path]::GetPathRoot($TargetDirectory).TrimEnd('\').TrimEnd(':')
$driveId = "${destDrive}:"
$targetDisk = $fixed | Where-Object DeviceID -eq $driveId
if (-not $targetDisk) { throw "Target volume ${driveId} is not a fixed local drive." }
$targetFreeGB = [math]::Round($targetDisk.FreeSpace/1GB,2)
if ($targetFreeGB -lt $MinimumFreeGB) { throw "Renderer matrix stopped before build: $driveId has $targetFreeGB GB free; require at least $MinimumFreeGB GB." }
$vcvars = 'D:\Visual Studio 2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat'
if (Test-Path $vcvars) {
    $environmentCommand = 'call "' + $vcvars + '" >nul && set'
    $devEnv = & $env:ComSpec /d /c $environmentCommand
    foreach ($entry in $devEnv) { if ($entry -match '^([^=]+)=(.*)$' -and $Matches[1] -notmatch '^=') { [Environment]::SetEnvironmentVariable($Matches[1],$Matches[2],'Process') } }
}
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
$env:CARGO_TARGET_DIR = $TargetDirectory
$env:CARGO_INCREMENTAL = '0'
$matrix = @(
    @{Name='software'; Feature='renderer-software'},
    @{Name='skia-software'; Feature='renderer-skia-software'},
    @{Name='skia-gpu'; Feature='renderer-skia'},
    @{Name='femtovg'; Feature='renderer-femtovg'}
)
$results = [System.Collections.Generic.List[object]]::new()
$gpu = @(Get-CimInstance Win32_VideoController -ErrorAction SilentlyContinue | Select-Object Name,DriverVersion,VideoProcessor,AdapterRAM)
$logsDirectory = Join-Path $root 'artifacts\batch-01\renderer-build-logs'
New-Item -ItemType Directory -Path $logsDirectory -Force | Out-Null
foreach ($item in $matrix) {
    $disk = Get-CimInstance Win32_LogicalDisk -Filter "DeviceID='$driveId'"
    $free = [math]::Round($disk.FreeSpace/1GB,2)
    if ($free -lt $MinimumFreeGB) {
        $results.Add([pscustomobject]@{Renderer=$item.Name; CargoFeature=$item.Feature; Status='BLOCKED'; ExitCode=$null; BuildSeconds=$null; TargetDirectory=$TargetDirectory; Executable=$null; Sha256=$null; Length=$null; FreeGBBefore=$free; Detail="Insufficient free space; requires $MinimumFreeGB GB."})
        continue
    }
    $artifactDir = Join-Path $root "artifacts\batch-01\renderer-binaries\$($item.Name)"
    if (Test-Path $artifactDir) { throw "Refusing to overwrite existing renderer artifact directory: $artifactDir" }
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $buildLog = Join-Path $logsDirectory "$($item.Name).log"
    $manifest = Join-Path $root 'poc\batch-01\Cargo.toml'
    $buildCommand = 'cargo build --locked --release --manifest-path "' + $manifest + '" --no-default-features --features ' + $item.Feature + ' > "' + $buildLog + '" 2>&1'
    & $env:ComSpec /d /c $buildCommand
    $code = $LASTEXITCODE
    $clock.Stop()
    if (Test-Path $buildLog) { Get-Content $buildLog | ForEach-Object { Write-Host $_ } }
    $builtExe = Join-Path $TargetDirectory 'release\adaptive-desktop-batch-01-poc.exe'
    $copiedExe = Join-Path $artifactDir 'adaptive-desktop-batch-01-poc.exe'
    if ($code -eq 0 -and (Test-Path $builtExe)) {
        New-Item -ItemType Directory -Path $artifactDir -Force | Out-Null
        Copy-Item -LiteralPath $builtExe -Destination $copiedExe
        $file = Get-Item -LiteralPath $copiedExe
        $hash = (Get-FileHash -LiteralPath $copiedExe -Algorithm SHA256).Hash.ToLowerInvariant()
        $meta = [pscustomobject]@{Renderer=$item.Name; CargoFeature=$item.Feature; Executable=$copiedExe; Sha256=$hash; Length=$file.Length; LastWriteTimeUtc=$file.LastWriteTimeUtc.ToString('o'); BuildSeconds=[math]::Round($clock.Elapsed.TotalSeconds,2); TargetDirectory=$TargetDirectory; SlintVersion='1.19.1'; GpuAdapters=$gpu; BuildLog=$buildLog; RuntimeRenderer='not yet runtime verified'}
        $meta | ConvertTo-Json -Depth 6 | Set-Content -Encoding utf8 (Join-Path $artifactDir 'build-metadata.json')
        $results.Add([pscustomobject]@{Renderer=$item.Name; CargoFeature=$item.Feature; Status='BUILT'; ExitCode=0; BuildSeconds=$meta.BuildSeconds; TargetDirectory=$TargetDirectory; Executable=$copiedExe; Sha256=$hash; Length=$file.Length; FreeGBBefore=$free; Detail='Copied and SHA-256 verified.'})
    } else {
        $results.Add([pscustomobject]@{Renderer=$item.Name; CargoFeature=$item.Feature; Status='BUILD_FAILED'; ExitCode=$code; BuildSeconds=[math]::Round($clock.Elapsed.TotalSeconds,2); TargetDirectory=$TargetDirectory; Executable=$null; Sha256=$null; Length=$null; FreeGBBefore=$free; BuildLog=$buildLog; Detail='Cargo build failed; exact compiler output is preserved in BuildLog.'})
    }
    $results | ConvertTo-Json -Depth 6 | Set-Content -Encoding utf8 (Join-Path $root 'poc\batch-01\renderer-matrix-results.json')
}
$results | Format-Table Renderer,Status,BuildSeconds,ExitCode,Sha256 -AutoSize
$results | ConvertTo-Json -Depth 6 | Set-Content -Encoding utf8 (Join-Path $root 'poc\batch-01\renderer-matrix-results.json')
if ($results.Where({$_.Status -ne 'BUILT'}).Count -gt 0) { exit 1 }
