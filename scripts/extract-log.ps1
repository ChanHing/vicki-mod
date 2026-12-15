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

function Build-Report {
    param([string]$LogPath, [string[]]$Lines)

    $startup = Dedupe ($Lines | Where-Object { $_ -match 'game found at|Vicki Mod 0\.|wears:|hook (?:placed|NOT placed|not placed)|stays off|never looked|NOT found|signature|not 1\.0\.2\.1|menu ready|fault|the hooks were' }) 25
    $pose    = Dedupe ($Lines | Where-Object { $_ -match '^pose:' }) 40
    $metaped = Dedupe ($Lines | Where-Object { $_ -match '^metaped:' }) 30
    $skin    = Dedupe ($Lines | Where-Object { $_ -match '^skin:' }) 30
    $decor   = Dedupe ($Lines | Where-Object { $_ -match 'apply_decor' }) 8
    $body    = Dedupe ($Lines | Where-Object { $_ -match '^body shape:|^body:' }) 45
    $settings = Dedupe ($Lines | Where-Object { $_ -match '^settings:' }) 8
    $menu    = Dedupe ($Lines | Where-Object { $_ -match '^menu:' }) 10

    # Unique cat:item pairs across every metaped line, with how often each was seen.
    $counts = @{}
    foreach ($l in ($Lines | Where-Object { $_ -match '^metaped:' })) {
        if ($l -match 'comps=\d+ (.+)$') {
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

    $report.Add('== startup / hooks ==')
    if ($startup.Count -eq 0) { $report.Add('(none)') } else { $report.AddRange($startup) }
    $report.Add('')

    $report.Add('== pose (standing fix) ==')
    if ($pose.Count -eq 0) { $report.Add('(none - log is from an older build or standing fix did not run)') } else { $report.AddRange($pose) }
    $report.Add('')

    $report.Add('== metaped (unique ped lines) ==')
    if ($metaped.Count -eq 0) { $report.Add('(none - skin=diagnose may be off, or the log is from an older version)') } else { $report.AddRange($metaped) }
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

    $report.Add('== body shape / height ==')
    if ($body.Count -eq 0) { $report.Add('(none)') } else { $report.AddRange($body) }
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
