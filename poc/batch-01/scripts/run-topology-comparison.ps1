param(
    [ValidateSet('software','skia-software','skia-gpu','femtovg')][string]$Renderer='software',
    [string]$BinaryRunId,
    [ValidateSet('separate','grouped')][string]$Topology='separate',
    [ValidateSet('idle','dock-hover','all','settings','interactive')][string]$Demo='idle',
    [ValidateSet('size','transform')][string]$Animation='size',
    [ValidateRange(0,1800)][int]$DurationSeconds=300,
    [switch]$Launch
)
$ErrorActionPreference='Stop'
& (Join-Path $PSScriptRoot 'run-renderer-screening.ps1') -Renderer $Renderer -BinaryRunId $BinaryRunId -Topology $Topology -Demo $Demo -Animation $Animation -DurationSeconds $DurationSeconds -Launch:$Launch

