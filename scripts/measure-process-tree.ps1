[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)][int]$RootProcessId,
    [ValidateRange(1, 86400)][int]$DurationSeconds = 60,
    [ValidateRange(250, 60000)][int]$IntervalMilliseconds = 1000,
    [string]$OutputPath = "performance-samples.csv"
)

$ErrorActionPreference = "Stop"
$root = Get-Process -Id $RootProcessId
$rootStart = $root.StartTime.ToUniversalTime().Ticks
$timer = [Diagnostics.Stopwatch]::StartNew()
$previous = @{}
$rows = [Collections.Generic.List[object]]::new()
$logicalCores = [Environment]::ProcessorCount

while ($timer.Elapsed.TotalSeconds -lt $DurationSeconds) {
    $currentRoot = Get-Process -Id $RootProcessId -ErrorAction SilentlyContinue
    if (!$currentRoot -or $currentRoot.StartTime.ToUniversalTime().Ticks -ne $rootStart) {
        Write-Warning "Root process exited. Sampling stopped."
        break
    }
    $snapshot = @(Get-CimInstance Win32_Process -Property ProcessId, ParentProcessId)
    $ids = [Collections.Generic.HashSet[int]]::new()
    [void]$ids.Add($RootProcessId)
    do {
        $added = $false
        foreach ($entry in $snapshot) {
            if ($ids.Contains([int]$entry.ParentProcessId) -and $ids.Add([int]$entry.ProcessId)) {
                $added = $true
            }
        }
    } while ($added)
    $privateBytes = 0L
    $workingSet = 0L
    $cpuDelta = 0.0
    $count = 0
    $next = @{}
    foreach ($processId in $ids) {
        try {
            $process = Get-Process -Id $processId -ErrorAction Stop
            $key = "${processId}:$($process.StartTime.ToUniversalTime().Ticks)"
            $cpu = $process.TotalProcessorTime.TotalSeconds
            $privateBytes += $process.PrivateMemorySize64
            $workingSet += $process.WorkingSet64
            if ($previous.ContainsKey($key)) {
                $cpuDelta += [Math]::Max(0, $cpu - $previous[$key].Cpu)
            }
            $next[$key] = @{ Cpu = $cpu }
            $count++
        } catch {
            # A child may exit between the process snapshot and sampling.
        }
    }
    $elapsed = $timer.Elapsed.TotalSeconds
    $interval = if ($rows.Count -gt 0) { $elapsed - $rows[$rows.Count - 1].ElapsedSeconds } else { 0 }
    $rows.Add([pscustomobject]@{
        ElapsedSeconds = [Math]::Round($elapsed, 3)
        ProcessCount = $count
        PrivateBytes = $privateBytes
        WorkingSetBytes = $workingSet
        CpuSingleCorePercent = if ($interval -gt 0) { [Math]::Round(100 * $cpuDelta / $interval, 2) } else { $null }
        LogicalCores = $logicalCores
    })
    $previous = $next
    Start-Sleep -Milliseconds $IntervalMilliseconds
}

$rows | Export-Csv -LiteralPath $OutputPath -NoTypeInformation -Encoding utf8
Write-Output "Saved $($rows.Count) samples to $OutputPath"
