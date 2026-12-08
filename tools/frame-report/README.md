# Compare frame timing windows

Run with Python 3.9 or newer. Give the log, a start (inclusive), an end
(exclusive) and a new output stem. Use the same scene and settings for each run.

    python frame_report.py run.log 2026-01-01T09:00:00-03:00 2026-01-01T12:02:00Z sample
    python -m unittest

This example selects two minutes starting at noon UTC. Both boundaries and
the presentation summary timestamps must include `Z` or a numeric offset
such as `+05:30`. Fractions of a second may contain up to six digits. The
tool compares instants in UTC and writes UTC timestamps ending in `Z`.
It rejects missing offsets, invalid timestamps and empty or reversed intervals.

The CSV keeps individual reports, selected by the timestamp of the presentation
summary. The JSON gives FPS from frame-weighted milliseconds, the median of
window P95 values and the largest reported interval. A full-run P95 cannot be
reconstructed from window percentiles. Boundaries select whole reports.

Optional GPU columns need `LARP_CARD_TIMES=1` and a matching frame count.
The logger lists only the heaviest zones. A missing zone stays unknown and
coverage counts reports containing each metric. Queue waits may overlap.

When the log includes the card-memory summary, the CSV also records per-window
VRAM and shared GPU-memory use and budgets. The JSON reports peak VRAM and
shared-memory use, their peak budget percentages, and per-field coverage.


## Exact title-frame intervals (opt-in)

Set `LARP_FRAME_CAPTURE` to an absolute path to a new file before launching
Larp directly. The launcher must pass the setting through after clearing
the LARP environment. The file will not overwrite a prior capture. Each
title-frame meter writes its Windows QPC timestamp and stream ID, 16 bytes
per frame, with no forced disk flush. Normal gameplay with this option
unset has no capture clock queries, locks or writes. Measure capture
overhead separately before relying on the benchmark.

    python frame_capture_report.py run.bin --list-streams
    python frame_capture_report.py run.bin --stream 0 --start-qpc 12345678 --end-qpc 23456789

Omit boundaries to summarize the entire selected stream, including loading
and pauses. For gameplay comparisons, mark equivalent gameplay phases
using QPC ticks (e.g. PowerShell's [Diagnostics.Stopwatch]::GetTimestamp()).
Both endpoints of each interval must fall inside the inclusive-start,
exclusive-end window. No interval is inferred between distinct presenters,
or before the first or after the last timestamp.

Average FPS is interval count divided by total elapsed time; lows are the
inverse mean duration of the slowest ceil(N/100) and ceil(N/1000) intervals.
All timing is computed from integer QPC ticks before conversion to seconds.
The report gives sample counts, tail counts, maximum and spike counts.
Fewer than 1000 intervals is flagged as a short sample. Check the Larp log
for capture errors, check phase coverage, and verify normal exit: a file
with a whole number of records does not prove that all frames were captured.

The record is the existing title-frame meter's arrival, including pacing
or waiting, not GPU completion or physical display. It does not count
additional generated swap-chain presents. PresentMon 2.x with
`--qpc_time` can provide a separate presentation trace on the same Windows
clock; its CPU-start timestamp is not the same event as this meter's
timestamp. Do not equate present counts with genuine frame counts. Validate
stream and event correspondence (especially with frame generation enabled)
on actual gameplay before claiming agreement.

## Fixed-route benchmark (Windows, Series X)

Launch with `launch-benchmark.ps1 -Clean`. Once the driver reaches the
same in-world starting point, run:

    .\run-fixed-route.ps1 -RunDirectory 'C:\path\to\Larp\benchmarks\RUN-ID' -Seconds 120

The script records a fixed QPC window, requests SC_CLOSE through the title's
verified lifecycle hook (allowing suspend/save), and finalizes only the
identified PresentMon session. It never force-kills the game. Analyze the
`gameplay_start` and `gameplay_end` marks, not the later close/exit marks.
If a window or recorder identity cannot be verified, or shutdown fails,
check the logs and close the game normally. Use identical route, settings,
cache state and duration across runs.

For an isolated shared-buffer-heap A/B on a build that implements
LARP_OPT_OWNED_SLAB, use `launch-benchmark.ps1 -Clean -OwnedSlabOff`
for the control and `-Clean` for the candidate. The requested override
is recorded in metadata; check the Larp log to confirm actual activation.

For worker-priority A/B tests use `-PipelineBoostOff` for the control. Keep
shared heaps at the same setting for both runs (e.g. `-OwnedSlabOff`).
Check activation and cumulative wait/priority counters in Larp's log.

## Cache preload

Use the installed launcher with -Clean -Preload for a dedicated rebuild of
previously catalogued pipelines. This sets LARP_PRELOAD=1 and does not start
PresentMon, frame-time capture, card timings or the performance overlay.
The shader translator invalidates incompatible translations automatically;
keep the existing created-pipeline catalog. Verify the run log contains
"pipelines: every queued one is made" and "pipelines: preload done, leaving"
with blobs_not_written=0, and confirm a normal exit. Newly encountered shaders
and pipelines may still require compilation later. Do not use preload results
as gameplay measurements.

For A/B testing the fed-heap fast paths use -HeapfeedOff on the control, with
all other switches held constant. Fed-heap merging remains disabled during
card timing or PIX GPU capture.

## PIX timing diagnostics

Launch with -Clean -PixTiming -OwnedSlabOff. This records the mode as
pix-timing-diagnostic, retains title frame capture and PresentMon, and
forwards title PIX event markers without loading the PIX GPU capture DLL
or enabling card timings. It is not a clean FPS benchmark.

Arm the usual 120-second route timer at the in-world starting point, then
immediately run capture-pix-timing.ps1 with the same -RunDirectory and
-PixToolPath pointing at the installed pixtool.exe. It requests two
five-second timing captures at route seconds 15 and 70, with CPU samples
and context-switch call stacks disabled. Capture command QPC envelopes
are stored separately from the route marks; actual capture durations
come from PIX. A failed or late capture is not a clean FPS result.
The route timer still uses the verified normal title shutdown path.

## Official stock v1.2.4 comparison

For the exact verified NVIDIA v1.2.4 release executable installed in bin,
use -Clean -StockV124, with -Preload first if needed. The launcher checks
the stock executable SHA-256 and refuses local optimization overrides.
It records stock metadata and PresentMon only, not a title-frame stream.
Use run-fixed-route.ps1 -StockManualClose with the same run directory.
At the 120-second endpoint, the timer marks the end and attempts an audible
cue; close the title normally with Alt+F4 or the window's close button.
No automatic SC_CLOSE is sent because this release does not log successful
lifecycle hook installation. The same PID/recorder identities, exit codes,
and suspend/save log are still checked. Compare consecutive Application
present timestamps with both endpoints inside the marked interval, on the
same swapchain; cross-check the candidate against its internal frame stream.
Do not mix diagnostics, generated frames, or post-route/manual-close time
into the comparison. Restore the tested development executable afterward.
