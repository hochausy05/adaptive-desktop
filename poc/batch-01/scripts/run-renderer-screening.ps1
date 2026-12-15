param(
    [ValidateSet('software','skia-software','skia-gpu','femtovg')][string]$Renderer='software',
    [string]$BinaryRunId,
    [ValidateSet('idle','dock-hover','all','interactive','settings','soak')][string]$Demo='idle',
    [ValidateSet('separate','grouped')][string]$Topology='grouped',
    [ValidateSet('size','transform')][string]$Animation='size',
    [ValidateRange(0,1800)][int]$DurationSeconds=300,
    [switch]$Launch
)
$ErrorActionPreference='Stop'
$root=(Resolve-Path (Join-Path $PSScriptRoot '..\..\..')).Path
$rendererName=if($Renderer -eq 'skia-gpu'){'skia'}else{$Renderer}
$binaryDir=Join-Path $root "artifacts\batch-01\review-fix-binaries\$BinaryRunId\$Renderer"
$exe=Join-Path $binaryDir 'adaptive-desktop-batch-01-poc.exe'
$metadataPath=Join-Path $binaryDir 'build-metadata.json'
if(-not(Test-Path -LiteralPath $exe) -or -not(Test-Path -LiteralPath $metadataPath)){throw "No review-fix binary for $Renderer at $binaryDir"}
$meta=Get-Content -Raw $metadataPath|ConvertFrom-Json
$hash=(Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLowerInvariant()
if($hash -ne $meta.Sha256){throw "SHA-256 mismatch; refusing to execute $exe"}
$args=@("--demo=$Demo","--renderer=$rendererName","--topology=$Topology","--dock-animation=$Animation")
if($DurationSeconds -gt 0){$args += "--duration-seconds=$DurationSeconds"}
if($Demo -eq 'interactive' -and $DurationSeconds -ne 0){throw 'Interactive mode requires DurationSeconds=0.'}
$gpu=@(Get-CimInstance Win32_VideoController -ErrorAction SilentlyContinue|Select-Object Name,DriverVersion,VideoProcessor,AdapterRAM)
$gpuJson=ConvertTo-Json -InputObject $gpu -Compress
if(-not $Launch){Write-Output ([pscustomobject]@{Mode='DRY RUN; no process launched';Executable=$exe;Sha256=$hash;Arguments=$args;GpuAdapterInventory=$gpuJson});return}
$runId=(Get-Date).ToUniversalTime().ToString('yyyyMMddTHHmmssZ')
$out=Join-Path $root "artifacts\batch-01\review-fix\$runId\$Renderer\$Demo-$Topology-$Animation"
if(Test-Path -LiteralPath $out){throw "Refusing to overwrite existing evidence: $out"}
New-Item -ItemType Directory -Path $out|Out-Null
$env:POC_GPU_ADAPTERS_JSON=$gpuJson
$env:Path="$env:USERPROFILE\.cargo\bin;$env:Path"
$args += @('--capture-once','--report-dir',$out)
if($env:POC_PROBE_TRANSITIONS -eq '1'){$args += '--probe-window-transitions'}
$process=Start-Process -FilePath $exe -ArgumentList $args -PassThru -WorkingDirectory $root -RedirectStandardOutput (Join-Path $out 'stdout.txt') -RedirectStandardError (Join-Path $out 'stderr.txt')
$samplerDuration=if($DurationSeconds -gt 0){$DurationSeconds}else{300}
$sampler=Start-Process -FilePath (Join-Path $PSHOME 'powershell.exe') -ArgumentList @('-NoProfile','-ExecutionPolicy','Bypass','-File',(Join-Path $PSScriptRoot 'run-benchmarks.ps1'),'-ProcessId',$process.Id,'-DurationSeconds',$samplerDuration,'-OutputPath',(Join-Path $out 'performance.csv'),'-ProcessOutputPath',(Join-Path $out 'performance-processes.csv'),'-SummaryPath',(Join-Path $out 'performance-summary.json')) -PassThru -WorkingDirectory $root -RedirectStandardOutput (Join-Path $out 'sampler-stdout.txt') -RedirectStandardError (Join-Path $out 'sampler-stderr.txt')
$timeout=if($DurationSeconds -gt 0){($DurationSeconds+120)*1000}else{[Timeout]::Infinite}
$exited=if($timeout -eq [Timeout]::Infinite){$process.WaitForExit();$true}else{$process.WaitForExit($timeout)}
$exitCode=if($exited){$process.ExitCode}else{$null}
if($DurationSeconds -gt 0){[void]$sampler.WaitForExit(($DurationSeconds+120)*1000)}
$samplerExited=$sampler.HasExited
$samplerExit=if($samplerExited){$sampler.ExitCode}else{$null}
$result=[pscustomobject]@{Renderer=$Renderer;Demo=$Demo;Topology=$Topology;Animation=$Animation;DurationSeconds=$DurationSeconds;WaitCompleted=$exited;ExitCode=$exitCode;SamplerExited=$samplerExited;SamplerExitCode=$samplerExit;Executable=$exe;Sha256=$hash;ArtifactDirectory=$out;Status=if($exited -and $exitCode -eq 0 -and $samplerExited -and $samplerExit -eq 0){'PROCESS PASS; runtime/manual acceptance still required'}elseif(-not $exited){'TIMEOUT; process left running for owner review'}else{'PROCESS OR SAMPLER FAILED'}}
$result|ConvertTo-Json -Depth 5|Set-Content -LiteralPath (Join-Path $out 'launch-result.json') -Encoding utf8
$result
if(-not $exited -or $exitCode -ne 0){exit 1}



