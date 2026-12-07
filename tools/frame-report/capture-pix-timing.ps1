param(
    [Parameter(Mandatory=$true)][string]$RunDirectory,
    [Parameter(Mandatory=$true)][string]$PixToolPath
)
# Dedicated timing diagnostics; never used for clean FPS measurements.
# Start once the normal route timer is armed. Two short, non-overlapping
# captures leave a generous gap before the title's normal lifecycle exit.
$ErrorActionPreference = 'Stop'
$r = (Resolve-Path -LiteralPath $RunDirectory).Path
$root = Split-Path -Parent (Split-Path -Parent $r)
$pix = (Resolve-Path -LiteralPath $PixToolPath).Path
if ([IO.Path]::GetFileName($pix) -ne 'pixtool.exe') { throw 'Expected pixtool.exe' }
$m = Get-Content -LiteralPath (Join-Path $r 'metadata.json') -Raw | ConvertFrom-Json
if ($m.mode -ne 'pix-timing-diagnostic' -or !$m.pix_markers_requested -or
    $m.profile -ne 'series-x' -or $m.PSObject.Properties.Name -contains 'larp_exit_code') {
    throw 'Expected active PIX timing diagnostic with forwarded markers'
}
$route = Get-Content -LiteralPath (Join-Path $r 'route-window.json') -Raw | ConvertFrom-Json
if ($route.larp_pid -ne $m.larp_pid -or $route.presentmon_pid -ne $m.presentmon_pid -or
    $route.duration_seconds -ne 120 -or $m.qpc_frequency -ne [Diagnostics.Stopwatch]::Frequency) {
    throw 'Expected verified 120-second route for this title and recorder'
}
$p = Get-Process -Id $m.larp_pid
$null = $p.Handle
$exe = Join-Path $root 'bin\larp.exe'
if ($p.ProcessName -ne 'larp' -or $p.Path -ne $exe -or
    (Get-FileHash -LiteralPath $exe).Hash -ne $m.executable_sha256) {
    throw 'Title identity mismatch'
}
$pm = Get-Process -Id $m.presentmon_pid
$session = 'Larp-' + (Split-Path -Leaf $r)
$command = (Get-CimInstance Win32_Process -Filter "ProcessId=$($pm.Id)").CommandLine
if ($pm.ProcessName -ne 'presentmon' -or $command -notlike "*--session_name $session*") {
    throw 'Recorder identity mismatch'
}
if (Get-Process pixtool -ErrorAction SilentlyContinue) { throw 'Another PIX CLI is active' }
$marks = Join-Path $r 'pix-capture-phases.csv'
New-Item -ItemType File -Path (Join-Path $r 'pix-capture-reservation') -ErrorAction Stop | Out-Null
function Mark([string]$Name,[string]$Label,[string]$Result) {
    [pscustomobject]@{
        phase=$Name; capture=$Label; qpc=[Diagnostics.Stopwatch]::GetTimestamp();
        utc=[DateTime]::UtcNow.ToString('o'); result=$Result
    } | Export-Csv -LiteralPath $marks -NoTypeInformation -Append
}
$freq = [Diagnostics.Stopwatch]::Frequency
foreach ($offset in @(15,70)) {
    $at = [long]$route.start_qpc + [long]$offset * $freq
    $now = [Diagnostics.Stopwatch]::GetTimestamp()
    if ($now -gt $at + 2*$freq) {
        Mark 'capture_skipped' "route-$offset" 'scheduled time missed'
        continue
    }
    while (($now = [Diagnostics.Stopwatch]::GetTimestamp()) -lt $at) {
        if ($p.HasExited) { throw 'Title exited before diagnostic capture' }
        Start-Sleep -Milliseconds ([int][Math]::Min(200,[Math]::Max(1,($at-$now)*1000/$freq)))
    }
    if ($p.HasExited -or ([long]$route.end_qpc - $now) -lt 35*$freq) {
        throw 'Insufficient route remaining for capture'
    }
    if (Get-Process pixtool -ErrorAction SilentlyContinue) { throw 'PIX CLI still active' }
    $label = "route-$offset"
    $file = Join-Path $r "$label.wpix"
    if (Test-Path -LiteralPath $file) { throw 'Capture file already exists' }
    Mark 'command_start' $label ''
    $c = Start-Process -FilePath $pix -ArgumentList @('attach',"$($p.Id)",'take-new-timing-capture',('"' + $file + '"'),'--duration=5000','--no-cpu-samples','--no-callstacks') -PassThru -NoNewWindow -RedirectStandardOutput (Join-Path $r "$label.stdout.txt") -RedirectStandardError (Join-Path $r "$label.stderr.txt")
    $null = $c.Handle
    if (!$c.WaitForExit(25000)) {
        Mark 'command_timeout' $label 'PIX left running; no second capture'
        throw 'PIX CLI did not finalize promptly; title timer remains independent'
    }
    Mark 'command_end' $label "$($c.ExitCode)"
    if ($c.ExitCode -ne 0 -or !(Test-Path -LiteralPath $file) -or (Get-Item -LiteralPath $file).Length -lt 4096) {
        throw 'PIX timing capture failed or output missing'
    }
    Write-Host "PIX_CAPTURE=$file bytes=$((Get-Item -LiteralPath $file).Length)"
}
