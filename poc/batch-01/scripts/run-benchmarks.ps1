param(
    [Parameter(Mandatory=$true)][int]$ProcessId,
    [int]$DurationSeconds=300,
    [string]$OutputPath='artifacts/batch-01/performance.csv',
    [string]$RuntimeReportPath=''
)
$ErrorActionPreference='Stop'

$processRows = Get-CimInstance Win32_Process
$processManifest = @()
$processIds = [System.Collections.Generic.HashSet[int]]::new()
[void]$processIds.Add($ProcessId)
$changed=$true
while($changed){
    $changed=$false
    foreach($process in $processRows){
        if($processIds.Contains([int]$process.ParentProcessId) -and -not $processIds.Contains([int]$process.ProcessId)){
            [void]$processIds.Add([int]$process.ProcessId); $changed=$true
        }
    }
}
$pidList=@($processIds)
foreach($targetProcessId in $pidList){
    $processInfo=$processRows | Where-Object {[int]$_.ProcessId -eq $targetProcessId} | Select-Object -First 1
    if($processInfo){$processManifest+= [pscustomobject]@{ProcessId=$targetProcessId;ParentProcessId=[int]$processInfo.ParentProcessId;Name=$processInfo.Name;ExecutablePath=$processInfo.ExecutablePath;CommandLine=$processInfo.CommandLine}}
}

$counterNames=@{}
try {
    $counterPaths=(Get-Counter -ListSet Process -ErrorAction Stop).Paths
    foreach($candidate in @('% Processor Time','Private Bytes','ID Process','Handle Count','Working Set - Private')){
        $path=$counterPaths | Where-Object {$_ -like "*\$candidate"} | Select-Object -First 1
        if($path){$counterNames[$candidate]=$path}
    }
} catch { $counterPaths=@() }

$processInstances=@{}
if($counterNames.ContainsKey('ID Process')){
    try {
        $idPath=$counterNames['ID Process'] -replace '\(\*\)','(*)'
        foreach($sample in (Get-Counter -Counter $idPath -MaxSamples 1).CounterSamples){
            $id=[int]$sample.CookedValue
            if($processIds.Contains($id)){$processInstances[$sample.InstanceName]=$id}
        }
    } catch {}
}

$gpuCounterTemplates=@{}
$gpuPaths=@{}
try {
    $gpuSet=Get-Counter -ListSet 'GPU Process Memory' -ErrorAction Stop
    foreach($targetProcessId in $pidList){
        $matching=@($gpuSet.PathsWithInstances | Where-Object {$_ -match "\(pid_$targetProcessId(?:_|\))"})
        $gpuPaths[$targetProcessId]=@($matching | Where-Object {$_ -match '\\Dedicated Usage$'}) + @($matching | Where-Object {$_ -match '\\Shared Usage$'})
    }
} catch { foreach($targetProcessId in $pidList){$gpuPaths[$targetProcessId]=@()} }

Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class PocWindowCounter {
  private delegate bool EnumWindowsProc(IntPtr hwnd, IntPtr lParam);
  [DllImport("user32.dll")] private static extern bool EnumWindows(EnumWindowsProc callback, IntPtr lParam);
  [DllImport("user32.dll")] private static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint processId);
  public static int Count(int[] pids) { int count=0; EnumWindows((hwnd,lp)=>{ uint pid; GetWindowThreadProcessId(hwnd,out pid); if(Array.IndexOf(pids,(int)pid)>=0) count++; return true; },IntPtr.Zero); return count; }
}
'@

$rows=[System.Collections.Generic.List[object]]::new()
$start=Get-Date
$end=$start.AddSeconds($DurationSeconds)
$baselineProcesses=@(foreach($targetProcessId in $pidList){try{Get-Process -Id $targetProcessId -ErrorAction Stop}catch{}})
$lastCpu=($baselineProcesses | Measure-Object -Property CPU -Sum).Sum
if($null -eq $lastCpu){$lastCpu=0.0}
$lastTime=Get-Date
while((Get-Date) -lt $end){
    $now=Get-Date
    $pidsNow=@(foreach($targetProcessId in $pidList){try{Get-Process -Id $targetProcessId -ErrorAction Stop}catch{}})
    if(-not $pidsNow.Count){break}
    $cpuSeconds=($pidsNow | Measure-Object -Property CPU -Sum).Sum
    if($null -eq $cpuSeconds){$cpuSeconds=0.0}
    $elapsed=[math]::Max(0.001,($now-$lastTime).TotalSeconds)
    $cpuPct=[math]::Max(0.0,(($cpuSeconds-$lastCpu)/$elapsed/[Environment]::ProcessorCount)*100.0)
    $lastCpu=$cpuSeconds; $lastTime=$now
    $metricValues=@{}
    foreach($name in @('Private Bytes','Working Set - Private','Handle Count')){$metricValues[$name]=0L}
    $specificPaths=[System.Collections.Generic.List[string]]::new()
    foreach($instance in $processInstances.Keys){
        foreach($counter in @('Private Bytes','Working Set - Private','Handle Count')){
            if($counterNames.ContainsKey($counter)){
                $specificPaths.Add(($counterNames[$counter] -replace '\(\*\)',"($instance)"))
            }
        }
    }
    $samplePaths=@($specificPaths.ToArray()) + @($gpuPaths.Values | ForEach-Object {$_})
    $dedicatedGpu=$null; $sharedGpu=$null
    if($samplePaths.Count){
        try {
            $counterSamples=(Get-Counter -Counter $samplePaths -MaxSamples 1).CounterSamples
            $dedicated=0.0; $shared=0.0; $dedicatedSeen=$false; $sharedSeen=$false
            foreach($sample in $counterSamples){
                if($sample.Path -match '\\Private Bytes$'){$metricValues['Private Bytes'] += [int64]$sample.CookedValue}
                elseif($sample.Path -match '\\Working Set - Private$'){$metricValues['Working Set - Private'] += [int64]$sample.CookedValue}
                elseif($sample.Path -match '\\Handle Count$'){$metricValues['Handle Count'] += [int64]$sample.CookedValue}
                elseif($sample.Path -match '\\GPU Process Memory\(pid_.*\\Dedicated Usage$'){$dedicated += $sample.CookedValue; $dedicatedSeen=$true}
                elseif($sample.Path -match '\\GPU Process Memory\(pid_.*\\Shared Usage$'){$shared += $sample.CookedValue; $sharedSeen=$true}
            }
            if($dedicatedSeen){$dedicatedGpu=[int64]$dedicated}; if($sharedSeen){$sharedGpu=[int64]$shared}
        } catch { }
    }
    $privateBytes=($pidsNow | Measure-Object -Property PrivateMemorySize64 -Sum).Sum
    $rows.Add([pscustomobject]@{
        Timestamp=$now.ToString('o'); RootProcessId=$ProcessId; ProcessIds=($pidList -join ';'); ProcessCount=$pidsNow.Count
        PrivateWorkingSetBytes=if($metricValues['Working Set - Private'] -gt 0){$metricValues['Working Set - Private']}else{$null}
        PrivateBytes=if($metricValues['Private Bytes'] -gt 0){$metricValues['Private Bytes']}else{$privateBytes}
        PrivateWorkingSetCounterAvailable=($metricValues['Working Set - Private'] -gt 0); CpuPercent=$cpuPct
        GpuDedicatedBytes=$dedicatedGpu; GpuSharedBytes=$sharedGpu; HandleCount=($pidsNow.Handles | Measure-Object -Sum | Select-Object -ExpandProperty Sum)
        HwndCount=[PocWindowCounter]::Count([int[]]$pidList); FrameTimingMs=$null
    })
    $elapsedSeconds=($now-$start).TotalSeconds
    if([int]$elapsedSeconds % 60 -eq 0){Write-Host ("sample {0}/{1}s; pids={2}; RAM private WS={3}" -f [int]$elapsedSeconds,$DurationSeconds,$pidsNow.Count,$metricValues['Working Set - Private'])}
    Start-Sleep -Seconds 1
}

$resolvedOutput=[IO.Path]::GetFullPath($OutputPath)
$outDir=[IO.Path]::GetDirectoryName($resolvedOutput)
if($outDir){New-Item -ItemType Directory -Force -Path $outDir | Out-Null}
$rows | Export-Csv -NoTypeInformation -Encoding utf8 -Path $resolvedOutput
function Get-Stats($values){
    $v=@($values | Where-Object {$null -ne $_} | ForEach-Object {[double]$_} | Sort-Object)
    if(-not $v.Count){return [pscustomobject]@{Available=$false;Min=$null;Median=$null;P95=$null;Max=$null;Samples=0}}
    $medianIndex=[int][math]::Floor(($v.Count-1)/2)
    $p95Index=[math]::Max(0,[int][math]::Ceiling(0.95*$v.Count)-1)
    $average=($v|Measure-Object -Average).Average
    return [pscustomobject]@{Available=$true;Min=$v[0];Median=$v[$medianIndex];P95=$v[$p95Index];Max=$v[-1];Average=$average;Samples=$v.Count}
}
$summary=[ordered]@{
    root_process_id=$ProcessId; process_ids=$pidList; process_manifest=$processManifest; process_count=(Get-Stats ($rows | ForEach-Object ProcessCount))
    private_working_set_bytes=(Get-Stats ($rows | ForEach-Object PrivateWorkingSetBytes))
    private_bytes=(Get-Stats ($rows | ForEach-Object PrivateBytes))
    cpu_percent=(Get-Stats ($rows | ForEach-Object CpuPercent))
    gpu_dedicated_bytes=(Get-Stats ($rows | ForEach-Object GpuDedicatedBytes))
    gpu_shared_bytes=(Get-Stats ($rows | ForEach-Object GpuSharedBytes))
    handle_count=(Get-Stats ($rows | ForEach-Object HandleCount))
    hwnd_count=(Get-Stats ($rows | ForEach-Object HwndCount))
    frame_render_timing=@{available=$false;reason='NOT AVAILABLE: stable Slint/Winit API has no presentation timing callback in this POC.'}
    ram_hard_ceiling_bytes=100000000; ram_max_within_ceiling=if(($rows | Measure-Object -Property PrivateWorkingSetBytes -Maximum).Maximum -ne $null){($rows | Measure-Object -Property PrivateWorkingSetBytes -Maximum).Maximum -le 100000000}else{$null}
    samples=$rows.Count; duration_seconds=if($rows.Count){($rows.Count-1)}else{0}; output_csv=$resolvedOutput
    gpu_counter_status=if(($rows | Where-Object {$null -ne $_.GpuDedicatedBytes -or $null -ne $_.GpuSharedBytes}).Count){'available'}else{'NOT AVAILABLE: no per-app GPU Process Memory counters found for these PIDs'}
}
$summaryPath=[IO.Path]::ChangeExtension($resolvedOutput,'.summary.json')
[IO.File]::WriteAllText($summaryPath,($summary|ConvertTo-Json -Depth 8),[Text.UTF8Encoding]::new($false))
Write-Host "Wrote $($rows.Count) samples to $resolvedOutput"
