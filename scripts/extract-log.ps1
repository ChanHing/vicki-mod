# Extracts the fields we need from vicki-mod.log into a small report.
# Usage: double-click extract-log.bat, or:
#   powershell -NoProfile -ExecutionPolicy Bypass -File extract-log.ps1 [path-to-log]
# The report is printed and also written as vicki-mod-report.txt beside the log.

$ErrorActionPreference = 'Stop'

param([string]$Log = '')

function Find-Log {
    param([string]$Explicit)
    if ($Explicit -and (Test-Path $Explicit)) { return (Resolve-Path $Explicit).Path }

    $candidates = New-Object System.Collections.Generic.List[string]
    $here = Split-Path -Parent $MyInvocation.MyCommand.Path
    $candidates.Add($here)
    $candidates.Add((Join-Path $here 'mods'))
    $candidates.Add((Join-Path (Get-Location) 'mods'))
    $candidates.Add((Join-Path $env:LOCALAPPDATA 'darner\mods'))

    $best = $null
    $bestTime = [datetime]::MinValue
    foreach ($dir in $candidates) {
        if (-not (Test-Path $dir)) { continue }
        foreach ($f in Get-ChildItem -LiteralPath $dir -Filter 'vicki-mod*.log' -File -ErrorAction SilentlyContinue) {
            if ($f.LastWriteTime -gt $bestTime) { $best = $f.FullName; $bestTime = $f.LastWriteTime }
        }
    }
    return $best
}

$logPath = Find-Log -Explicit $Log
if (-not $logPath) {
    Write-Host 'No vicki-mod.log found.' -ForegroundColor Yellow
    Write-Host 'Checked: this script folder, its mods subfolder, .\mods, %LOCALAPPDATA%\darner\mods'
    Write-Host 'Pass the log path as an argument: extract-log.ps1 "C:\path\vicki-mod.log"'
    exit 1
}

$lines = Get-Content -LiteralPath $logPath
Write-Host ("Log: {0}  ({1} lines, modified {2})" -f $logPath, $lines.Count, (Get-Item -LiteralPath $logPath).LastWriteTime)

function Dedupe {
    param([string[]]$Lines, [int]$Cap)
    $seen = @{}
    $out = New-Object System.Collections.Generic.List[string]
    foreach ($l in $Lines) {
        $k = $l.ToLowerInvariant()
        if (-not $seen.ContainsKey($k)) {
            $seen[$k] = $true
            $out.Add($l)
            if ($out.Count -ge $Cap) { break }
        }
    }
    , $out.ToArray()
}

$header  = Dedupe ($lines | Where-Object { $_ -match 'game found at|Vicki Mod 0\.9|wears:|hook (?:placed|NOT placed|not placed)|stays off|metaped: accessor|signature check' }) 20
$metaped = Dedupe ($lines | Where-Object { $_ -match '^metaped:' }) 30
$skin    = Dedupe ($lines | Where-Object { $_ -match '^skin:' }) 30
$decor   = Dedupe ($lines | Where-Object { $_ -match 'apply_decor call' }) 8
$settings = Dedupe ($lines | Where-Object { $_ -match '^settings:' }) 6
$body    = Dedupe ($lines | Where-Object { $_ -match '^body shape:' }) 10

# Unique cat:item pairs across every metaped line, with how often each was seen.
$counts = @{}
foreach ($l in ($lines | Where-Object { $_ -match '^metaped:' })) {
    if ($l -match 'comps=\d+ (.+)$') {
        foreach ($tok in $Matches[1].Split(' ')) {
            if ($tok -match '^[0-9a-fA-F]{8}:[0-9a-fA-F]{8}$') {
                $k = $tok.ToLowerInvariant()
                $counts[$k] = 1 + [int]$counts[$k]
            }
        }
    }
}
$compList = ($counts.GetEnumerator() | Sort-Object Value -Descending | ForEach-Object { '{0} x{1}' -f $_.Key, $_.Value })

$report = New-Object System.Collections.Generic.List[string]
$report.Add('Vicki Mod log report — generated ' + (Get-Date -Format 'yyyy-MM-dd HH:mm'))
$report.Add('Log: ' + $logPath)
$report.Add('')
$report.Add('== startup ==')
$report.AddRange($header)
$report.Add('')
$report.Add('== metaped (unique lines) ==')
if ($metaped.Count -eq 0) { $report.Add('(none — skin=diagnose may be off, or the log is from an older version)') }
else { $report.AddRange($metaped) }
$report.Add('')
$report.Add('== unique components (cat:item, seen N times) ==')
if ($compList.Count -eq 0) { $report.Add('(none)') }
else { $report.AddRange($compList) }
$report.Add('')
$report.Add('== skin ==')
$report.AddRange($skin)
$report.Add('')
$report.Add('== apply_decor ==')
if ($decor.Count -eq 0) { $report.Add('(none)') }
else { $report.AddRange($decor) }
$report.Add('')
$report.Add('== settings ==')
$report.AddRange($settings)
$report.Add('')
$report.Add('== body shape ==')
$report.AddRange($body)
$report.Add('')

$text = $report -join "`r`n"
$outPath = Join-Path (Split-Path -Parent $logPath) 'vicki-mod-report.txt'
[System.IO.File]::WriteAllText($outPath, $text)

Write-Host ''
Write-Host $text
Write-Host ''
Write-Host ('Report written to: ' + $outPath)
Write-Host 'Send that report file (vicki-mod-report.txt), not the whole log.'
