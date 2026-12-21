<#
.SYNOPSIS
  Times Nimbra's email views and message editors on this PC: WebView2 and Blitz for
  emails, WebView2's editor page and Nimbra's own editor for messages.

.DESCRIPTION
  Each run starts nimbra.exe on the sample mailbox (NIMBRA_DEMO=1) with its own empty
  settings and caches, in a temporary folder, so nothing of a real Nimbra is read or
  changed. The app times itself (NIMBRA_BENCH, src/bench.rs): first email at launch, the
  next and previous conversations, Reply, and unfolding the reply's quote. The script adds
  the number of processes, their memory and CPU time, and prints medians per combination.

  Your own Nimbra must be closed first, its tray icon included: Windows runs one Nimbra
  per user.

.EXAMPLE
  powershell -ExecutionPolicy Bypass -File .\bench.ps1
  powershell -ExecutionPolicy Bypass -File .\bench.ps1 -Runs 5 -Exe C:\nimbra\nimbra.exe
#>
param(
    [string]$Exe = (Join-Path $PSScriptRoot 'nimbra.exe'),
    [string]$Mails = (Join-Path $PSScriptRoot 'mails'),
    [int]$Runs = 3,
    [string]$Out = (Join-Path $PSScriptRoot ("results-" + (Get-Date -Format 'yyyyMMdd-HHmmss')))
)

$ErrorActionPreference = 'Stop'

if (-not (Test-Path $Exe)) { throw "No nimbra.exe at $Exe (give -Exe)." }
if (-not (Test-Path $Mails)) { throw "No mails folder at $Mails (give -Mails)." }
if (Get-Process nimbra -ErrorAction SilentlyContinue) {
    throw 'Nimbra is running. Quit it first (also from its tray icon): Windows runs one Nimbra per user.'
}
New-Item -ItemType Directory -Force $Out | Out-Null

# The emails: the corpus, and one long one made of ten of them (some 400 KB), named so that
# it is among the sample's conversations (they take the first files in name order).
$mailDir = Join-Path $Out 'mails'
New-Item -ItemType Directory -Force $mailDir | Out-Null
Copy-Item (Join-Path $Mails '*.html') $mailDir
$longest = Get-ChildItem $mailDir -Filter *.html | Sort-Object Length -Descending | Select-Object -First 1
$big = (Get-Content $longest.FullName -Raw) * 10
Set-Content -Path (Join-Path $mailDir 'cz-long.html') -Value $big -Encoding UTF8

$combos = @(
    @{ Name = 'WebView2 + WebView2 editor'; Html = 'webview'; Editor = 'webview' },
    @{ Name = 'Blitz + Nimbra editor';      Html = 'blitz';   Editor = 'native' },
    @{ Name = 'Blitz + WebView2 editor';    Html = 'blitz';   Editor = 'webview' },
    @{ Name = 'WebView2 + Nimbra editor';   Html = 'webview'; Editor = 'native' }
)

# This PC, for the record.
$gpu = (Get-CimInstance Win32_VideoController | ForEach-Object { $_.Name }) -join '; '
$cpu = (Get-CimInstance Win32_Processor | Select-Object -First 1).Name
$os = (Get-CimInstance Win32_OperatingSystem).Caption
$webview2 = (Get-ItemProperty -ErrorAction SilentlyContinue `
    'HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}').pv
$machine = [ordered]@{ cpu = $cpu; gpu = $gpu; os = $os; webview2 = $webview2; exe = (Resolve-Path $Exe).Path }
$machine | ConvertTo-Json | Set-Content (Join-Path $Out 'machine.json')
Write-Host "CPU: $cpu"
Write-Host "GPU: $gpu"
Write-Host "OS:  $os, WebView2 $webview2"
Write-Host ''

# nimbra.exe and everything under it (WebView2's msedgewebview2.exe processes).
function Get-Tree([int]$Root) {
    $all = Get-CimInstance Win32_Process | Select-Object ProcessId, ParentProcessId, Name
    $ids = New-Object System.Collections.Generic.List[int]
    $ids.Add($Root)
    $grew = $true
    while ($grew) {
        $grew = $false
        foreach ($p in $all) {
            if ($ids.Contains([int]$p.ParentProcessId) -and -not $ids.Contains([int]$p.ProcessId)) {
                $ids.Add([int]$p.ProcessId); $grew = $true
            }
        }
    }
    $ids | ForEach-Object { Get-Process -Id $_ -ErrorAction SilentlyContinue }
}

function Get-Median($values) {
    $v = @($values | Where-Object { $_ -ne $null } | Sort-Object)
    if ($v.Count -eq 0) { return $null }
    $mid = [int][math]::Floor($v.Count / 2)
    if ($v.Count % 2) { return [double]$v[$mid] }
    return ([double]$v[$mid - 1] + [double]$v[$mid]) / 2
}

$results = New-Object System.Collections.Generic.List[object]
$saved = @{}
foreach ($name in 'APPDATA', 'LOCALAPPDATA', 'NIMBRA_DEMO', 'NIMBRA_HTML', 'NIMBRA_EDITOR',
    'NIMBRA_BENCH', 'NIMBRA_DEMO_HTML_DIR') {
    $saved[$name] = [Environment]::GetEnvironmentVariable($name, 'Process')
}

try {
    # Runs outside, combinations inside: what drifts (heat, updates) is shared out.
    for ($run = 1; $run -le $Runs; $run++) {
        foreach ($combo in $combos) {
            $root = Join-Path $env:TEMP ("nimbra-bench\" + [guid]::NewGuid())
            New-Item -ItemType Directory -Force (Join-Path $root 'roaming'), (Join-Path $root 'local') | Out-Null
            $json = Join-Path $root 'bench.json'
            $env:APPDATA = Join-Path $root 'roaming'
            $env:LOCALAPPDATA = Join-Path $root 'local'
            $env:NIMBRA_DEMO = '1'
            $env:NIMBRA_HTML = $combo.Html
            $env:NIMBRA_EDITOR = $combo.Editor
            $env:NIMBRA_BENCH = $json
            $env:NIMBRA_DEMO_HTML_DIR = $mailDir
            Write-Host -NoNewline ("run {0}/{1}  {2,-28} " -f $run, $Runs, $combo.Name)
            $app = Start-Process -FilePath $Exe -PassThru
            $deadline = (Get-Date).AddMinutes(4)
            while (-not (Test-Path $json) -and -not $app.HasExited -and (Get-Date) -lt $deadline) {
                Start-Sleep -Milliseconds 200
            }
            $row = [ordered]@{ run = $run; combo = $combo.Name; html = $combo.Html; editor = $combo.Editor }
            if (Test-Path $json) {
                # The app holds on for 5 s with the reply open: count what runs now.
                Start-Sleep -Milliseconds 1500
                $tree = @(Get-Tree $app.Id)
                $row.processes = $tree.Count
                $row.private_mb = [math]::Round(($tree | Measure-Object PrivateMemorySize64 -Sum).Sum / 1MB)
                $row.working_set_mb = [math]::Round(($tree | Measure-Object WorkingSet64 -Sum).Sum / 1MB)
                $row.cpu_s = [math]::Round(($tree | ForEach-Object { $_.TotalProcessorTime.TotalSeconds } |
                    Measure-Object -Sum).Sum, 2)
                Start-Sleep -Milliseconds 200
                $times = Get-Content $json -Raw | ConvertFrom-Json
                foreach ($p in $times.PSObject.Properties) { $row[$p.Name] = $p.Value }
                Write-Host ("first {0} ms, next {1} ms, reply {2} ms, unfold {3} ms" -f `
                    $times.first, (Get-Median $times.next), $times.reply_first, (Get-Median $times.unfold))
            } else {
                Write-Host 'no result (it ended or took over 4 minutes)'
                $row.failed = $true
            }
            if (-not $app.WaitForExit(30000)) {
                Get-Tree $app.Id | Stop-Process -Force -ErrorAction SilentlyContinue
            }
            Start-Sleep -Seconds 1
            # Its WebView2 processes may linger a moment before the folder can go.
            Remove-Item -Recurse -Force $root -ErrorAction SilentlyContinue
            $results.Add([pscustomobject]$row)
        }
    }
} finally {
    foreach ($name in $saved.Keys) {
        [Environment]::SetEnvironmentVariable($name, $saved[$name], 'Process')
    }
}

$results | ForEach-Object { $_ | ConvertTo-Json -Compress -Depth 4 } |
    Set-Content (Join-Path $Out 'runs.jsonl')

# Medians per combination: of each run's own figure (for lists, the median of all the
# steps of all runs).
$summary = foreach ($combo in $combos) {
    $rows = @($results | Where-Object { $_.combo -eq $combo.Name -and -not $_.failed })
    $all = { param($field) $rows | ForEach-Object { $_.$field } | ForEach-Object { $_ } }
    [pscustomobject][ordered]@{
        combination       = $combo.Name
        'first ms'        = Get-Median ($rows | ForEach-Object { $_.first })
        'next ms'         = Get-Median (& $all 'next')
        'prev ms'         = Get-Median (& $all 'prev')
        'reply 1st ms'    = Get-Median ($rows | ForEach-Object { $_.reply_first })
        'reply ms'        = Get-Median (& $all 'reply')
        'unfold 1st ms'   = Get-Median ($rows | ForEach-Object { $_.unfold_first })
        'unfold ms'       = Get-Median (& $all 'unfold')
        processes         = Get-Median ($rows | ForEach-Object { $_.processes })
        'private MB'      = Get-Median ($rows | ForEach-Object { $_.private_mb })
        'working set MB'  = Get-Median ($rows | ForEach-Object { $_.working_set_mb })
        'CPU s'           = Get-Median ($rows | ForEach-Object { $_.cpu_s })
        'poll ms'         = Get-Median ($rows | ForEach-Object { $_.poll })
        runs              = $rows.Count
    }
}
Write-Host ''
$summary | Format-Table -AutoSize | Out-String -Width 250 | Write-Host
$summary | Export-Csv -NoTypeInformation (Join-Path $Out 'summary.csv')
Write-Host "Results in $Out (summary.csv, runs.jsonl, machine.json)."
Write-Host 'Unfold is timed for the Nimbra editor only: the WebView2 page folds its quote itself.'
