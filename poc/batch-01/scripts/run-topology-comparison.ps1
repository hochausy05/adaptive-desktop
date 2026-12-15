param([Parameter(Mandatory=$true)][string]$Renderer='software',[int]$DurationSeconds=300)
$ErrorActionPreference='Stop'
$root=(Resolve-Path (Join-Path $PSScriptRoot '..\..\..')).Path
$binaryDir=Join-Path $root "artifacts\batch-01\renderer-binaries\$Renderer"
$exe=Join-Path $binaryDir 'adaptive-desktop-batch-01-poc.exe'
$meta=Get-Content -Raw (Join-Path $binaryDir 'build-metadata.json')|ConvertFrom-Json
if((Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLowerInvariant() -ne $meta.Sha256){throw 'Refusing to execute binary with a mismatched SHA-256.'}
$gpu=@(Get-CimInstance Win32_VideoController -ErrorAction SilentlyContinue|Select-Object Name,DriverVersion,VideoProcessor,AdapterRAM)
$env:POC_GPU_ADAPTERS_JSON=ConvertTo-Json -InputObject $gpu -Compress
$results=[System.Collections.Generic.List[object]]::new()
foreach($topology in @('separate','grouped')){
    foreach($demo in @('idle','dock-hover','all','settings')){
        $out=Join-Path $root "artifacts\batch-01\topology-comparison\$Renderer\$topology\$demo"
        New-Item -ItemType Directory -Force -Path $out|Out-Null
        $args=@("--demo=$demo","--renderer=$Renderer","--topology=$topology",'--dock-animation=size','--capture-once',"--duration-seconds=$DurationSeconds","--report-dir=$out")
        $process=Start-Process -FilePath $exe -ArgumentList $args -PassThru -WorkingDirectory $root -RedirectStandardOutput (Join-Path $out 'stdout.txt') -RedirectStandardError (Join-Path $out 'stderr.txt')
        & (Join-Path $PSScriptRoot 'run-benchmarks.ps1') -ProcessId $process.Id -DurationSeconds $DurationSeconds -OutputPath (Join-Path $out 'performance.csv')
        try{$process.WaitForExit(60000)|Out-Null}catch{Stop-Process -Id $process.Id -ErrorAction SilentlyContinue}
        $process.Refresh(); $reportPath=Join-Path $out 'runtime-report.json'
        $report=if(Test-Path $reportPath){Get-Content -Raw $reportPath|ConvertFrom-Json}else{$null}
        $passed=$null -ne $report -and $report.topology -eq $topology -and $report.actual_hwnd_count -eq $report.expected_hwnd_count -and $process.ExitCode -eq 0
        $results.Add([pscustomobject]@{Renderer=$Renderer;Topology=$topology;Demo=$demo;DurationSeconds=$DurationSeconds;ExitCode=$process.ExitCode;ExpectedHwndCount=$report.expected_hwnd_count;ActualHwndCount=$report.actual_hwnd_count;Status=if($passed){'PASS'}else{'FAIL_OR_INCOMPLETE'};ArtifactDirectory=$out})
        Write-Host "$Renderer $topology $demo $(if($passed){'PASS'}else{'FAIL_OR_INCOMPLETE'})"
    }
}
$results|ConvertTo-Json -Depth 6|Set-Content -Encoding utf8 (Join-Path $root 'poc\batch-01\topology-comparison-results.json')
if($results.Where({$_.Status -ne 'PASS'}).Count){exit 1}
