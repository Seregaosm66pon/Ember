# Use the real Windows renderer with an isolated, offline fixture.
[CmdletBinding()]
param(
    [ValidateSet('default', 'small', '1080p')]
    [string[]]$Size = @('default', '1080p'),
    [int]$BudgetMB = 200,
    [ValidateRange(1, 20)]
    [int]$Cycles = 1,
    [switch]$Uncapped,
    [switch]$LongNotes
)
$ErrorActionPreference = 'Stop'
$previousPreview = $env:EMBER_PREVIEW
$previousCycles = $env:EMBER_MEMORY_CYCLES
Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    cargo build --release --locked --features preview
    if ($LASTEXITCODE -ne 0) { throw 'Failed to build the memory test.' }
    $exe = (Resolve-Path .\target\release\ember.exe).Path
    $worst = 0L
    $worstPrivate = 0L
    $env:EMBER_MEMORY_CYCLES = "$Cycles"
    foreach ($resolution in $Size) {
        $env:EMBER_PREVIEW = "memory-$resolution"
        if ($LongNotes) { $env:EMBER_PREVIEW += '-long' }
        if ($Uncapped) { $env:EMBER_PREVIEW += '-uncapped' }
        $app = Start-Process -FilePath $exe -WindowStyle Hidden -PassThru
        $watch = [Diagnostics.Stopwatch]::StartNew()
        $results = [ordered]@{}
        try {
            while (-not $app.HasExited) {
                if ($watch.Elapsed.TotalSeconds -gt 60 * $Cycles) { throw 'Memory test timed out.' }
                $app.Refresh()
                if ($app.HasExited) { break }
                try {
                    $title = $app.MainWindowTitle
                    $working = $app.WorkingSet64
                    $peak = $app.PeakWorkingSet64
                    $privateBytes = $app.PrivateMemorySize64
                } catch {
                    if ($app.HasExited) { break }
                    throw
                }
                $worst = [Math]::Max($worst, $peak)
                $worstPrivate = [Math]::Max($worstPrivate, $privateBytes)
                if ($title -like 'Ember test - *') {
                    $stage = $title.Substring(13)
                    $results[$stage] = [PSCustomObject]@{
                        Stage = $stage
                        WorkingSetMB = [Math]::Round($working / 1e6, 1)
                        PeakWorkingSetMB = [Math]::Round($peak / 1e6, 1)
                        PrivateCommitMB = [Math]::Round($privateBytes / 1e6, 1)
                    }
                }
                Start-Sleep -Milliseconds 25
            }
            $app.WaitForExit()
            $results.Values | Format-Table -AutoSize
            if ($app.ExitCode -ne 0 -or $results.Count -ne 8 * $Cycles) {
                throw "Incomplete run. Exit code $($app.ExitCode), $($results.Count) of $(8 * $Cycles) stages."
            }
        } finally {
            if (-not $app.HasExited) {
                [void]$app.CloseMainWindow()
                if (-not $app.WaitForExit(2000)) { $app.Kill() }
            }
            $app.Dispose()
        }
    }
    Write-Output "Peak working set $worst bytes. Budget $BudgetMB MB (decimal)."
    Write-Output "Highest sampled private commit $worstPrivate bytes."
    if ($worst -gt $BudgetMB * 1e6) { throw 'Ember exceeded the RAM budget.' }
} finally {
    $env:EMBER_PREVIEW = $previousPreview
    $env:EMBER_MEMORY_CYCLES = $previousCycles
    Pop-Location
}
