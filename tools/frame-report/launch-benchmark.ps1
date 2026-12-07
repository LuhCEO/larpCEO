# Starts the game with the program in this folder, in its window, and waits for it to end. Started by
# series-x.cmd (the game sees an Xbox Series X) and series-s.cmd (which passes -SeriesS); both hand on
# -Intro, which keeps the game's intro video.
#
# The game's folder is read from game-dir.txt (configure.cmd writes it), the frame-rate cap and the
# stream budget from options.ini, both in the package's folder, at each launch. The shader cache, the
# game's saves and settings, and the log stay there too: cache\, data\, logs\play.log (written anew at
# each launch).
param([switch]$Intro, [switch]$SeriesS, [switch]$Clean, [string]$PresentMonPath, [switch]$OwnedSlabOff, [switch]$PipelineBoostOff, [switch]$HeapfeedOff, [switch]$Preload, [switch]$PixTiming, [switch]$StockV124)
$ErrorActionPreference = 'Stop'
if ($PixTiming -and (!$Clean -or $Preload)) { throw '-PixTiming requires -Clean and cannot be combined with -Preload' }
$bin = $PSScriptRoot
$here = Split-Path -Parent $bin
$exeHash = (Get-FileHash -LiteralPath (Join-Path $bin 'larp.exe') -Algorithm SHA256).Hash
$stockHash = '81C91BD9CB52651537B29D1D1E05B83B15B553514357D7AD21EEED4DB2C8F897'
if ($StockV124) {
    if ($exeHash -ne $stockHash -or !$Clean -or $SeriesS -or $PixTiming -or
        $OwnedSlabOff -or $PipelineBoostOff -or $HeapfeedOff) {
        throw 'Stock comparison requires the verified original NVIDIA v1.2.4 binary, -Clean, Series X and no local optimization overrides'
    }
} elseif ($exeHash -eq $stockHash) {
    throw 'Verified stock v1.2.4 executable: explicitly request -StockV124'
}

$gameFile = Join-Path $here 'game-dir.txt'
if (-not (Test-Path $gameFile)) { throw 'no game-dir.txt: run configure.cmd first' }
$gameDir = (Get-Content $gameFile -TotalCount 1).Trim()
$title = Join-Path $gameDir 'game_scarlett_master.exe'
if (-not (Test-Path $title)) { throw "no game at ${title}: run configure.cmd again" }

# options.ini: `key = value` lines, `;` starts a comment. A key left out keeps the value below.
$ini = Join-Path $here 'options.ini'
$opt = @{ frame_rate = '60'; stream_budget = 'default' }
if (Test-Path $ini) {
    foreach ($line in Get-Content $ini) {
        $t = ($line -replace '[;#].*$', '').Trim()
        if (-not $t) { continue }
        $k, $v = $t -split '=', 2 | ForEach-Object { $_.Trim().ToLowerInvariant() }
        if ($null -eq $v -or -not $opt.ContainsKey($k)) { throw "${ini}: not an option: $line" }
        $opt[$k] = $v
    }
}
if ($opt['frame_rate'] -notin '30', '40', '60') {
    throw "${ini}: frame_rate is 30, 40 or 60, not $($opt['frame_rate'])"
}
if ($opt['stream_budget'] -notmatch '^(default|[1-9][0-9]{0,6})$') {
    throw "${ini}: stream_budget is default or a number of MB (as 2000), not $($opt['stream_budget'])"
}

# Only these switches: none taken over from the shell this is started in.
Get-ChildItem env:LARP_* | ForEach-Object { Remove-Item "env:$($_.Name)" }
$env:LARP_CACHE_DIR = Join-Path $here 'cache'
$env:LARP_DATA_DIR = Join-Path $here 'data'
$env:LARP_FRAME_RATE = $opt['frame_rate']
$env:LARP_DLSS_PATH = Join-Path $bin 'dlss'
$env:LARP_FSR_PATH = Join-Path $bin 'fsr'
$env:LARP_DS_TRIGGERS = '1'
$env:LARP_PROMPTS = 'auto'
$env:LARP_TRAINER = '1'
if (-not $Clean -and -not $Preload) {
    $env:LARP_CARD_TIMES = '1'
    $env:LARP_PERF_OVERLAY = 'medium'
}
if ($OwnedSlabOff) { $env:LARP_OPT_OWNED_SLAB = '0' }
if ($PipelineBoostOff) { $env:LARP_OPT_PIPELINE_BOOST = '0' }
if ($HeapfeedOff) { $env:LARP_OPT_HEAPFEED = '0' }
if ($Preload) { $env:LARP_PRELOAD = '1' }
# Timing captures need title markers, not the GPU-capture DLL or card timestamps.
if ($PixTiming) { $env:LARP_PIX_MARKERS = '1' }
$env:LARP_LOG = 'info'
# Optional: uncomment to enable MFGUnlocker (DLSS FG on RTX 30-series) or HDR10 output:
# $env:LARP_MFG_UNLOCKER = '1'
# $env:LARP_HDR = '1'

$logs = Join-Path $here 'logs'
New-Item -ItemType Directory -Force $env:LARP_CACHE_DIR, $env:LARP_DATA_DIR, $logs | Out-Null
$runId = (Get-Date -Format 'yyyyMMdd-HHmmss') + '-' + [Guid]::NewGuid().ToString('N').Substring(0,8)
$runDir = Join-Path $here "benchmarks/$runId"
New-Item -ItemType Directory -Path $runDir -ErrorAction Stop | Out-Null
$log = Join-Path $runDir 'larp.log'
if (-not $Preload -and -not $StockV124) { $env:LARP_FRAME_CAPTURE = Join-Path $runDir 'title-frames.bin' }
$marks = Join-Path $runDir 'phases.csv'
function Mark-Phase([string]$Name) {
    [pscustomobject]@{ phase=$Name; qpc=[Diagnostics.Stopwatch]::GetTimestamp(); utc=[DateTime]::UtcNow.ToString('o') } |
        Export-Csv -LiteralPath $marks -NoTypeInformation -Append
}
$meta = [ordered]@{
    stock_v124 = [bool]$StockV124
    mode = $(if ($Preload) { 'preload' } elseif ($PixTiming) { 'pix-timing-diagnostic' } elseif ($Clean) { 'clean' } else { 'diagnostic' })
    started_utc = [DateTime]::UtcNow.ToString('o')
    qpc_frequency = [Diagnostics.Stopwatch]::Frequency
    profile = $(if ($SeriesS) { 'series-s' } else { 'series-x' })
    frame_rate = $opt['frame_rate']
    stream_budget = $opt['stream_budget']
    owned_slab_requested = $(if ($OwnedSlabOff) { 'off' } else { 'default' })
    pipeline_boost_requested = $(if ($PipelineBoostOff) { 'off' } else { 'default' })
    pix_markers_requested = [bool]$PixTiming
    heapfeed_requested = $(if ($HeapfeedOff) { 'off' } else { 'default' })
    executable_sha256 = $exeHash
}
$meta | ConvertTo-Json | Set-Content -LiteralPath (Join-Path $runDir 'metadata.json') -Encoding UTF8
if ($StockV124) {
    @('Official unmodified LarpCity v1.2.4 Windows NVIDIA', 'Release: https://github.com/larpcity/larp/releases/tag/v1.2.4',
        "SHA256: $exeHash", 'PresentMon-only benchmark; no internal title-frame stream or local optimization overrides') |
        Set-Content -LiteralPath (Join-Path $runDir 'BUILD.txt') -Encoding ASCII
} elseif (Test-Path (Join-Path $here 'BUILD.txt')) {
    Copy-Item -LiteralPath (Join-Path $here 'BUILD.txt') -Destination (Join-Path $runDir 'BUILD.txt')
}
if ($Clean -and -not $Preload -and -not $PresentMonPath) {
    $cmd = Get-Command presentmon.exe -ErrorAction SilentlyContinue
    if ($cmd) { $PresentMonPath = $cmd.Source }
    else {
        $packages = Join-Path $env:LOCALAPPDATA 'Microsoft/WinGet/Packages'
        $pm = Get-ChildItem -LiteralPath $packages -Directory -ErrorAction SilentlyContinue |
            Where-Object Name -like 'Intel.PresentMon.Console_*' |
            ForEach-Object { Get-ChildItem -LiteralPath $_.FullName -Recurse -File -Filter presentmon.exe } |
            Select-Object -First 1
        if ($pm) { $PresentMonPath = $pm.FullName }
    }
}
Set-Location $here
$args_ = @('run', "`"$title`"", '--execute')
if ($SeriesS) { $args_ += @('--console', 'series-s') }
if ($opt['stream_budget'] -ne 'default') { $args_ += @('--stream-budget', $opt['stream_budget']) }
$args_ += '--'
if (-not $Intro) { $args_ += '-skipToIIS' }
Write-Host "game: $title, as an Xbox Series $(if ($SeriesS) { 'S' } else { 'X' })"
Write-Host "options.ini: $($opt['frame_rate']) frames a second, stream budget $($opt['stream_budget'])"
Write-Host "log:  $log"
Mark-Phase "launch"
$p = Start-Process -FilePath (Join-Path $bin 'larp.exe') -ArgumentList $args_ -NoNewWindow -PassThru `
    -RedirectStandardOutput $log -RedirectStandardError "$log.err"
$null = $p.Handle
$meta['larp_pid'] = $p.Id
$presentMon = $null
if ($Clean -and -not $Preload -and $PresentMonPath) {
    try {
        $pmArgs = @('--process_id', $p.Id, '--qpc_time', '--v2_metrics', '--track_frame_type',
                    '--no_console_stats', '--terminate_on_proc_exit',
                    '--session_name', "Larp-$runId", '--output_file', ('"' + (Join-Path $runDir 'presentmon.csv') + '"'))
        $presentMon = Start-Process -FilePath $PresentMonPath -ArgumentList $pmArgs -NoNewWindow -PassThru -RedirectStandardOutput (Join-Path $runDir 'presentmon.stdout.txt') -RedirectStandardError (Join-Path $runDir 'presentmon.stderr.txt')
        $meta['presentmon_pid'] = $presentMon.Id
    } catch { Write-Warning "PresentMon could not start: $_"; $meta['presentmon_error'] = "$_" }
} elseif ($Clean -and -not $Preload) { Write-Warning 'PresentMon not found; only internal timings will be recorded.' }
$meta | ConvertTo-Json | Set-Content -LiteralPath (Join-Path $runDir 'metadata.json') -Encoding UTF8
Write-Host "benchmark folder: $runDir"
$p.WaitForExit()
Mark-Phase "exit"
$meta['larp_exit_code'] = $p.ExitCode
if ($presentMon) {
    if ($presentMon.WaitForExit(10000)) { $meta['presentmon_exit_code'] = $presentMon.ExitCode }
    else { Write-Warning 'PresentMon has not exited; verify capture finalization.'; $meta['presentmon_pending'] = $true }
}
$meta | ConvertTo-Json | Set-Content -LiteralPath (Join-Path $runDir 'metadata.json') -Encoding UTF8
Get-Content "$log.err" | Add-Content $log
Remove-Item -LiteralPath "$log.err"
Write-Host "exit $($p.ExitCode)"
exit $p.ExitCode
