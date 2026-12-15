# Extracts the fields we need from vicki-mod.log into a small report.
# Drag a log file onto extract-log.bat, or run:
#   powershell -NoProfile -ExecutionPolicy Bypass -File extract-log.ps1 "C:\path\vicki-mod.log"
# Without an argument it looks for the newest vicki-mod*.log next to the script / in mods.
# The report is written as vicki-mod-report.txt beside the log and printed on screen.

param([Parameter(Position=0)][string]$Path = '')

$ErrorActionPreference = 'Stop'

function Find-Log {
    param([string]$Explicit)
    if ($Explicit -and (Test-Path -LiteralPath $Explicit -PathType Leaf)) {
        return (Resolve-Path -LiteralPath $Explicit).Path
    }
    if ($Explicit) {
        Write-Host ("Log not found: " + $Explicit) -ForegroundColor Yellow
    }

    $candidates = New-Object System.Collections.Generic.List[string]
    $here = $PSScriptRoot
    $candidates.Add($here)
    $candidates.Add((Join-Path $here 'mods'))
    $candidates.Add((Join-Path (Get-Location).Path 'mods'))
    $candidates.Add((Join-Path (Get-Location).Path '.'))
    if ($env:LOCALAPPDATA) { $candidates.Add((Join-Path $env:LOCALAPPDATA 'darner\mods')) }

    $best = $null
    $bestTime = [datetime]::MinValue
    foreach ($dir in $candidates) {
        if (-not (Test-Path -LiteralPath $dir)) { continue }
        foreach ($f in Get-ChildItem -LiteralPath $dir -Filter 'vicki-mod*.log' -File -ErrorAction SilentlyContinue) {
            if ($f.LastWriteTime -gt $bestTime) { $best = $f.FullName; $bestTime = $f.LastWriteTime }
        }
    }
    return $best
}

function Read-Lines {
    param([string]$File)
    try {
        return @(Get-Content -LiteralPath $File -Encoding UTF8 -ErrorAction Stop)
    } catch {
        # The game may still hold the log open; read a copy instead.
        $tmp = Join-Path $env:TEMP ('vicki-log-' + [guid]::NewGuid().ToString('N') + '.txt')
        try {
            Copy-Item -LiteralPath $File -Destination $tmp -Force
            return @(Get-Content -LiteralPath $tmp -Encoding UTF8)
        } finally {
            if (Test-Path -LiteralPath $tmp) { Remove-Item -LiteralPath $tmp -Force -ErrorAction SilentlyContinue }
        }
    }
}

# The log puts "YYYY-MM-DD HH:MM:SS.mmm  " in front of every line (a few header
# lines have no stamp). Messages are matched on the unstamped text, while the
# report keeps the original lines with their timestamps.
function Strip-Stamp {
    param([string[]]$Lines)
    $out = New-Object System.Collections.Generic.List[string]
    foreach ($l in $Lines) {
        if ($null -eq $l) { $out.Add(''); continue }
        if ($l -match '^\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2}\.\d{3}\s+(.*)$') { $out.Add($Matches[1]) }
        else { $out.Add($l) }
    }
    return ,$out.ToArray()
}

function Dedupe {
    param([string[]]$Lines, [int]$Cap)
    $seen = @{}
    $out = New-Object System.Collections.Generic.List[string]
    foreach ($l in $Lines) {
        if ($null -eq $l) { continue }
        $k = $l.ToLowerInvariant()
        if (-not $seen.ContainsKey($k)) {
            $seen[$k] = $true
            $out.Add($l)
            if ($out.Count -ge $Cap) { break }
        }
    }
    return ,$out.ToArray()
}

# Original (stamped) lines whose message matches $Pattern, deduplicated.
function Pick {
    param([string[]]$Orig, [string[]]$Plain, [string]$Pattern, [int]$Cap)
    $picked = New-Object System.Collections.Generic.List[string]
    for ($i = 0; $i -lt $Orig.Count; $i++) {
        if ($Plain[$i] -match $Pattern) { $picked.Add($Orig[$i]) }
    }
    return Dedupe $picked.ToArray() $Cap
}

function Build-Report {
    param([string]$LogPath, [string[]]$Lines)

    $orig = @($Lines)
    $plain = Strip-Stamp $orig

    $startup = Pick $orig $plain 'game found at|Vicki Mod 0\.|wears:|hook (?:placed|NOT placed|not placed)|stays off|never looked|NOT found|signature|not 1\.0\.2\.1|menu ready|fault|the hooks were|settings:' 40
    $metaped = Pick $orig $plain '^metaped:' 40
    $skin    = Pick $orig $plain '^skin:' 40
    $decor   = Pick $orig $plain 'apply_decor' 10
    $body    = Pick $orig $plain '^body shape:|^body:' 60
    $settings = Pick $orig $plain '^settings:' 10
    $menu    = Pick $orig $plain '^menu:' 15

    # Unique cat:item pairs across every metaped line, with how often each was seen.
    $counts = @{}
    for ($i = 0; $i -lt $plain.Count; $i++) {
        if ($plain[$i] -match '^metaped:.*?comps=\d+ (.+)$') {
            foreach ($tok in $Matches[1].Split(' ')) {
                $t = $tok.Trim()
                if ($t -match '^[0-9a-fA-F]{8}:[0-9a-fA-F]{8}$') {
                    $k = $t.ToLowerInvariant()
                    $counts[$k] = 1 + [int]$counts[$k]
                }
            }
        }
    }
    $compList = @($counts.GetEnumerator() | Sort-Object Value -Descending | ForEach-Object { '{0} x{1}' -f $_.Key, $_.Value })

    $report = New-Object System.Collections.Generic.List[string]
    $report.Add('Vicki Mod log report - generated ' + (Get-Date -Format 'yyyy-MM-dd HH:mm'))
    $report.Add('Log: ' + $LogPath)
    $report.Add('Lines: ' + $Lines.Count)
    $report.Add('')

    $report.Add('== startup / hooks / settings ==')
    if ($startup.Count -eq 0) { $report.Add('(none)') } else { $report.AddRange($startup) }
    $report.Add('')

    $report.Add('== body shape / sliders ==')
    if ($body.Count -eq 0) { $report.Add('(none - body shape module did not log or is off)') } else { $report.AddRange($body) }
    $report.Add('')

    $report.Add('== metaped (unique ped lines) ==')
    if ($metaped.Count -eq 0) { $report.Add('(none - skin=diagnose may be off, or no ped components were read)') } else { $report.AddRange($metaped) }
    $report.Add('')

    $report.Add('== unique components (cat:item, seen N times) ==')
    if ($compList.Count -eq 0) { $report.Add('(none)') } else { $report.AddRange($compList) }
    $report.Add('')

    $report.Add('== skin ==')
    if ($skin.Count -eq 0) { $report.Add('(none)') } else { $report.AddRange($skin) }
    $report.Add('')

    $report.Add('== apply_decor ==')
    if ($decor.Count -eq 0) { $report.Add('(none)') } else { $report.AddRange($decor) }
    $report.Add('')

    $report.Add('== settings ==')
    if ($settings.Count -eq 0) { $report.Add('(none)') } else { $report.AddRange($settings) }
    $report.Add('')

    $report.Add('== menu ==')
    if ($menu.Count -eq 0) { $report.Add('(none)') } else { $report.AddRange($menu) }
    $report.Add('')

    return ($report -join "`r`n")
}

$logPath = Find-Log -Explicit $Path
if (-not $logPath) {
    Write-Host 'No vicki-mod.log found.' -ForegroundColor Yellow
    Write-Host 'Drag vicki-mod.log onto extract-log.bat, or pass the path as an argument.'
    exit 1
}

$lines = Read-Lines -File $logPath
$stamp = (Get-Item -LiteralPath $logPath).LastWriteTime
Write-Host ("Log: {0}  ({1} lines, modified {2})" -f $logPath, $lines.Count, $stamp)

$text = Build-Report -LogPath $logPath -Lines $lines

$outPath = Join-Path (Split-Path -Parent $logPath) 'vicki-mod-report.txt'
try {
    $utf8NoBom = New-Object System.Text.UTF8Encoding($false)
    [System.IO.File]::WriteAllText($outPath, $text, $utf8NoBom)
} catch {
    $outPath = Join-Path $env:TEMP 'vicki-mod-report.txt'
    $utf8NoBom = New-Object System.Text.UTF8Encoding($false)
    [System.IO.File]::WriteAllText($outPath, $text, $utf8NoBom)
}

Write-Host ''
Write-Host $text
Write-Host ''
Write-Host ('Report written to: ' + $outPath)
Write-Host 'Send that report file (vicki-mod-report.txt), not the whole log.'
