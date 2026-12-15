param([Parameter(Mandatory=$true)][string]$Renderer='software',[string]$Topology='grouped',[int]$DurationSeconds=1800)
$ErrorActionPreference='Stop'
$root=(Resolve-Path (Join-Path $PSScriptRoot '..\..\..')).Path
$binaryDir=Join-Path $root "artifacts\batch-01\renderer-binaries\$Renderer"
$exe=Join-Path $binaryDir 'adaptive-desktop-batch-01-poc.exe'
$meta=Get-Content -Raw (Join-Path $binaryDir 'build-metadata.json')|ConvertFrom-Json
$hash=(Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLowerInvariant()
if($hash -ne $meta.Sha256){throw 'Refusing to execute binary with a mismatched SHA-256.'}
$gpu=@(Get-CimInstance Win32_VideoController -ErrorAction SilentlyContinue|Select-Object Name,DriverVersion,VideoProcessor,AdapterRAM)
$env:POC_GPU_ADAPTERS_JSON=ConvertTo-Json -InputObject $gpu -Compress
$out=Join-Path $root "artifacts\batch-01\combined-soak\$Renderer\$Topology"
New-Item -ItemType Directory -Force -Path $out|Out-Null
$args=@('--demo=soak',"--renderer=$Renderer","--topology=$Topology",'--dock-animation=size','--capture-once',"--duration-seconds=$DurationSeconds","--report-dir=$out")
$process=Start-Process -FilePath $exe -ArgumentList $args -PassThru -WorkingDirectory $root -RedirectStandardOutput (Join-Path $out 'stdout.txt') -RedirectStandardError (Join-Path $out 'stderr.txt')
& (Join-Path $PSScriptRoot 'run-benchmarks.ps1') -ProcessId $process.Id -DurationSeconds $DurationSeconds -OutputPath (Join-Path $out 'performance.csv')
try{$process.WaitForExit(60000)|Out-Null}catch{Stop-Process -Id $process.Id -ErrorAction SilentlyContinue}
$process.Refresh()
$report=if(Test-Path (Join-Path $out 'runtime-report.json')){Get-Content -Raw (Join-Path $out 'runtime-report.json')|ConvertFrom-Json}else{$null}
$result=[pscustomobject]@{Renderer=$Renderer;Topology=$Topology;DurationSeconds=$DurationSeconds;ExitCode=$process.ExitCode;Executable=$exe;ExecutableSha256=$hash;SoakTransitions=$report.soak_transition_count;StyleMismatches=$report.soak_style_mismatch_count;ArtifactDirectory=$out}
$result|ConvertTo-Json -Depth 5|Set-Content -Encoding utf8 (Join-Path $out 'soak-result.json')
if($process.ExitCode -ne 0 -or $null -eq $report){exit 1}
