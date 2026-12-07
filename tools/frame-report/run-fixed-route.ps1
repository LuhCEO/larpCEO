param(
    [Parameter(Mandatory=$true)][string]$RunDirectory,
    [ValidateRange(1,3600)][int]$Seconds = 120
)
# Arm after the driver reaches the repeatable in-world start point.
# Only close the identified benchmark title through its lifecycle hook.
$ErrorActionPreference = 'Stop'
$r = (Resolve-Path -LiteralPath $RunDirectory).Path
$runId = Split-Path -Leaf $r
$root = Split-Path -Parent (Split-Path -Parent $r)
$metadata = Join-Path $r 'metadata.json'
$marks = Join-Path $r 'phases.csv'
$route = Join-Path $r 'route-window.json'
$m = Get-Content -LiteralPath $metadata -Raw | ConvertFrom-Json
if ($m.mode -notin @('clean','pix-timing-diagnostic') -or $m.profile -ne 'series-x' -or
    $m.PSObject.Properties.Name -contains 'larp_exit_code') {
    throw 'Expected an active clean or PIX timing Series X benchmark'
}
$p = Get-Process -Id $m.larp_pid
$pm = Get-Process -Id $m.presentmon_pid
$null = $p.Handle
$null = $pm.Handle
$expectedExe = Join-Path $root 'bin\larp.exe'
if ($p.ProcessName -ne 'larp' -or $p.Path -ne $expectedExe -or
    (Get-FileHash -LiteralPath $expectedExe).Hash -ne $m.executable_sha256) {
    throw 'Larp executable identity mismatch'
}
$session = "Larp-$runId"
$command = (Get-CimInstance Win32_Process -Filter "ProcessId=$($pm.Id)").CommandLine
if ($pm.ProcessName -ne 'presentmon' -or $command -notlike "*--session_name $session*") {
    throw 'PresentMon session identity mismatch'
}
if ((Import-Csv -LiteralPath $marks).phase -contains 'gameplay_start') {
    throw 'A route is already armed'
}
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class LarpBenchmarkClose {
    [DllImport("user32.dll", SetLastError=true)]
    public static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint pid);
    [DllImport("user32.dll", CharSet=CharSet.Unicode, ExactSpelling=true, SetLastError=true)]
    public static extern IntPtr GetPropW(IntPtr hwnd, string name);
    [DllImport("user32.dll", SetLastError=true)]
    [return: MarshalAs(UnmanagedType.Bool)]
    public static extern bool PostMessageW(IntPtr hwnd, uint message, UIntPtr wParam, IntPtr lParam);
}
'@
function Get-TitleWindow {
    $p.Refresh()
    if ($p.HasExited) { throw 'Benchmark title already exited' }
    $hwnd = $p.MainWindowHandle
    $owner = [uint32]0
    if ($hwnd -eq [IntPtr]::Zero -or
        [LarpBenchmarkClose]::GetWindowThreadProcessId($hwnd,[ref]$owner) -eq 0 -or
        $owner -ne [uint32]$p.Id) {
        throw 'No verified title window owned by benchmark PID; no close sent'
    }
    # v1.2.4 keeps original procedures in a process-local map, not SetPropW.
    # Verify the successful hook's exact HWND in this run's own log.
    # Old installed builds still use the previous property.
    $hooked = [LarpBenchmarkClose]::GetPropW($hwnd,'larp.wndproc') -ne [IntPtr]::Zero
    if (!$hooked) {
        $pattern = 'benchmark: title lifecycle hook installed.*hwnd=' + $hwnd.ToInt64() + '(?:\D|$)'
        foreach ($log in @((Join-Path $r 'larp.log'),(Join-Path $r 'larp.log.err'))) {
            if (Test-Path -LiteralPath $log) {
                if (Select-String -LiteralPath $log -SimpleMatch 'benchmark: title lifecycle hook installed' | Where-Object { ($_.Line -replace '\x1b\[[0-9;]*m','') -match $pattern } | Select-Object -First 1) { $hooked = $true; break }
            }
        }
    }
    if (!$hooked) { throw 'No verified Larp lifecycle hook; no close sent' }
    return $hwnd
}
$null = Get-TitleWindow
# Reserve the route file before writing phase marks; a second armer fails.
New-Item -ItemType File -Path $route -ErrorAction Stop | Out-Null
$start = [Diagnostics.Stopwatch]::GetTimestamp()
$freq = [Diagnostics.Stopwatch]::Frequency
$utc = [DateTime]::UtcNow
$end = $start + [long]$Seconds * $freq
function Mark([string]$Name,[long]$Qpc,[datetime]$Time) {
    [pscustomobject]@{phase=$Name;qpc=$Qpc;utc=$Time.ToString('o')} |
        Export-Csv -LiteralPath $marks -NoTypeInformation -Append
}
Mark 'gameplay_start' $start $utc
[ordered]@{
    duration_seconds=$Seconds;start_qpc=$start;end_qpc=$end
    start_utc=$utc.ToString('o');end_utc=$utc.AddSeconds($Seconds).ToString('o')
    larp_pid=$p.Id;presentmon_pid=$pm.Id
    exit_method='WM_SYSCOMMAND / SC_CLOSE via Larp suspend/save hook'
} | ConvertTo-Json | Set-Content -LiteralPath $route -Encoding UTF8
Write-Host "ARMED: $($utc.ToString('o')) to $($utc.AddSeconds($Seconds).ToString('o'))"
while ([Diagnostics.Stopwatch]::GetTimestamp() -lt $end) {
    if ($p.HasExited) { throw 'Title exited before the fixed route ended' }
    $left = ($end - [Diagnostics.Stopwatch]::GetTimestamp()) * 1000 / $freq
    if ($left -gt 0) {
        Start-Sleep -Milliseconds ([int][Math]::Min(250,[Math]::Max(1,$left)))
    }
}
Mark 'gameplay_end' $end ($utc.AddSeconds($Seconds))
$hwnd = Get-TitleWindow
# CloseMainWindow sends WM_CLOSE, which bypasses Larp's SC_CLOSE hook.
if (![LarpBenchmarkClose]::PostMessageW($hwnd,0x0112,[UIntPtr]::new([uint32]0xF060),[IntPtr]::Zero)) {
    throw "SC_CLOSE failed: $([Runtime.InteropServices.Marshal]::GetLastWin32Error())"
}
Mark 'close_requested' ([Diagnostics.Stopwatch]::GetTimestamp()) ([DateTime]::UtcNow)
if (!$p.WaitForExit(30000)) { throw 'Title did not close; left running, no force kill' }
Write-Host "LARP_EXIT=$($p.ExitCode)"
# Wait for launcher to finish writing metadata and merging its stderr log.
$deadline = [DateTime]::UtcNow.AddSeconds(30)
do {
    Start-Sleep -Milliseconds 250
    $m = Get-Content -LiteralPath $metadata -Raw | ConvertFrom-Json
    $finalized = ($m.PSObject.Properties.Name -contains 'larp_exit_code') -and
        !(Test-Path -LiteralPath (Join-Path $r 'larp.log.err'))
} until ($finalized -or [DateTime]::UtcNow -ge $deadline)
if (!$finalized) { throw 'Launcher finalization not confirmed' }
if (!$pm.HasExited) {
    $stop = Start-Process -FilePath $pm.Path -ArgumentList @('--terminate_existing_session','--session_name',$session) -PassThru -Wait -NoNewWindow
    if ($stop.ExitCode -ne 0 -or !$pm.WaitForExit(10000)) {
        throw 'PresentMon graceful finalization failed'
    }
    $m | Add-Member -NotePropertyName presentmon_stop_exit_code -NotePropertyValue $stop.ExitCode -Force
}
$m | Add-Member -NotePropertyName presentmon_pending -NotePropertyValue $false -Force
$m | Add-Member -NotePropertyName presentmon_csv_verified -NotePropertyValue ((Get-Item -LiteralPath (Join-Path $r 'presentmon.csv')).Length -gt 1000) -Force
$hookObserved = [bool](Select-String -LiteralPath (Join-Path $r 'larp.log') -SimpleMatch 'title: constraining then suspending (window closed)' -Quiet)
$m | Add-Member -NotePropertyName lifecycle_close_observed -NotePropertyValue $hookObserved -Force
$m | ConvertTo-Json | Set-Content -LiteralPath $metadata -Encoding UTF8
Get-Content -LiteralPath $metadata
if ($p.ExitCode -ne 0 -or !$hookObserved -or !$m.presentmon_csv_verified) {
    throw 'Route captured but clean shutdown or recorder finalization not verified'
}
