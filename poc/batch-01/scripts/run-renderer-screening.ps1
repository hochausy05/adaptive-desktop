param([int]$DurationSeconds=300,[string]$Topology='grouped',[switch]$IncludeTransform)
$ErrorActionPreference='Continue'
$root=(Resolve-Path (Join-Path $PSScriptRoot '..\..\..')).Path
$gpuAdapters=@(Get-CimInstance Win32_VideoController -ErrorAction SilentlyContinue | Select-Object Name,DriverVersion,VideoProcessor,AdapterRAM)
$env:POC_GPU_ADAPTERS_JSON=ConvertTo-Json -Compress -InputObject $gpuAdapters
$results=[System.Collections.Generic.List[object]]::new()
foreach($renderer in @('software','skia-software','skia-gpu','femtovg')){
    $binaryDir=Join-Path $root "artifacts\batch-01\renderer-binaries\$renderer"
    $exe=Join-Path $binaryDir 'adaptive-desktop-batch-01-poc.exe'
    $metadataPath=Join-Path $binaryDir 'build-metadata.json'
    if(-not(Test-Path $exe)){Write-Warning "$renderer has no built binary; skipping its runtime scenarios.";continue}
    $meta=Get-Content -Raw $metadataPath | ConvertFrom-Json
    $actualHash=(Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLowerInvariant()
    if($actualHash -ne $meta.Sha256){throw "Hash mismatch for $exe; refusing to execute."}
    $runFeature=$meta.CargoFeature
    $runtimeRenderer=switch($renderer){'skia-gpu'{'skia'} default{$renderer}}
    foreach($demo in @('idle','dock-hover','all')){
        $animations=if($IncludeTransform){@('size','transform')}else{@('size')}
        foreach($animation in $animations){
            $scenario="${demo}-$animation"
            $out=Join-Path $root "artifacts\batch-01\renderer-screening\$renderer\$scenario"
            New-Item -ItemType Directory -Force -Path $out | Out-Null
            $args=@("--demo=$demo","--renderer=$runtimeRenderer","--topology=$Topology","--dock-animation=$animation",'--capture-once',"--duration-seconds=$DurationSeconds","--report-dir=$out")
            $clock=[Diagnostics.Stopwatch]::StartNew()
            $process=Start-Process -FilePath $exe -ArgumentList $args -PassThru -WorkingDirectory $root -RedirectStandardOutput (Join-Path $out 'stdout.txt') -RedirectStandardError (Join-Path $out 'stderr.txt')
            & (Join-Path $PSScriptRoot 'run-benchmarks.ps1') -ProcessId $process.Id -DurationSeconds $DurationSeconds -OutputPath (Join-Path $out 'performance.csv') -RuntimeReportPath (Join-Path $out 'runtime-report.json')
            try { [void]$process.WaitForExit(60000) } catch { Stop-Process -Id $process.Id -ErrorAction SilentlyContinue }
            $process.Refresh()
            $clock.Stop()
            $exitCode=try{$process.ExitCode}catch{$null}
            $report=if(Test-Path (Join-Path $out 'runtime-report.json')){Get-Content -Raw (Join-Path $out 'runtime-report.json')|ConvertFrom-Json}else{$null}
            $runtimeMatch=($null -ne $report -and $report.renderer_requested -eq $runtimeRenderer -and $report.renderer_compiled -eq $runtimeRenderer -and $report.renderer_initialized_without_fallback -eq $true)
            $completed=($null -ne $process -and $process.HasExited)
            $status=if($runtimeMatch -and $completed -and $null -eq $exitCode){'RUNTIME_VERIFIED_EXIT_CODE_UNAVAILABLE'}elseif($runtimeMatch -and $completed -and $exitCode -eq 0){'PASS'}else{'FAIL_OR_INCOMPLETE'}
            $results.Add([pscustomobject]@{Renderer=$renderer;CargoFeature=$runFeature;Demo=$demo;Animation=$animation;Topology=$Topology;DurationSeconds=$DurationSeconds;ObservedWallSeconds=[math]::Round($clock.Elapsed.TotalSeconds,2);ProcessExited=$completed;ExitCode=$exitCode;RuntimeRenderer=$report.renderer_compiled;RuntimeVerified=$runtimeMatch;Executable=$exe;ExecutableSha256=$actualHash;Status=$status;ArtifactDirectory=$out})
            Write-Host "$renderer $scenario $status"
        }
    }
}
$resultPath=Join-Path $root 'poc\batch-01\renderer-screening-results.json'
$results|ConvertTo-Json -Depth 7|Set-Content -Encoding utf8 $resultPath
if($results.Where({$_.Status -notin @('PASS','RUNTIME_VERIFIED_EXIT_CODE_UNAVAILABLE')}).Count){exit 1}
