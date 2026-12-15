param([ValidateSet('software','skia-software','skia-gpu','femtovg')][string]$Renderer='software',[Parameter(Mandatory=$true)][string]$BinaryRunId,[ValidateSet('separate','grouped')][string]$Topology='grouped',[ValidateRange(1,1800)][int]$DurationSeconds=1800,[switch]$Launch)
$ErrorActionPreference='Stop'
$root=(Resolve-Path (Join-Path $PSScriptRoot '..\..\..')).Path
$exe=Join-Path $root "artifacts\batch-01\review-fix-binaries\$BinaryRunId\$Renderer\adaptive-desktop-batch-01-poc.exe"
$metadata=Join-Path (Split-Path $exe) 'build-metadata.json'
if(-not(Test-Path -LiteralPath $exe) -or -not(Test-Path -LiteralPath $metadata)){throw "No review-fix binary available for $Renderer"}
$meta=Get-Content -Raw $metadata|ConvertFrom-Json
$hash=(Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLowerInvariant()
if($hash -ne $meta.Sha256){throw 'Refusing to launch binary whose SHA-256 differs from metadata.'}
if(-not $Launch){Write-Output ([pscustomobject]@{Mode='DRY RUN; no process launched';Renderer=$Renderer;Topology=$Topology;Demo='soak';DurationSeconds=$DurationSeconds;Executable=$exe;Sha256=$hash});return}
& (Join-Path $PSScriptRoot 'run-renderer-screening.ps1') -Renderer $Renderer -BinaryRunId $BinaryRunId -Topology $Topology -Demo 'soak' -Animation 'size' -DurationSeconds $DurationSeconds -Launch



