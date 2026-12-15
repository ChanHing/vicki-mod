# Extracts the fields we need from vicki-mod.log into a small report.
# Double-click extract-log.bat (or run this script) to use the default log:
#   J:\7\vodka-win64\mods\vicki-mod.log
# Or drag one/more log files onto extract-log.bat, or pass a path:
#   powershell -NoProfile -ExecutionPolicy Bypass -File extract-log.ps1 "C:\path\vicki-mod.log"
# The report is written as vicki-mod-report.txt beside the log and printed on screen.

param([Parameter(Position=0)][string]$Path = '')

$ErrorActionPreference = 'Stop'
$DefaultLog = 'J:\7\vodka-win64\mods\vicki-mod.log'

function Find-Log {
    param([string]$Explicit)
    if ($Explicit) {
        if (Test-Path -LiteralPath $Explicit -PathType Leaf) {
            return (Resolve-Path -LiteralPath $Explicit).Path
        }
        Write-Host ("Log not found: " + $Explicit) -ForegroundColor Yellow
    }
    if (Test-Path -LiteralPath $DefaultLog -PathType Leaf) {
        return $DefaultLog
    }

    $candidates = New-Object System.Collections.Generic.List[string]
    if ($PSScriptRoot) { $candidates.Add($PSScriptRoot) }
    $candidates.Add([System.IO.Path]::GetDirectoryName($DefaultLog))
    $candidates.Add((Join-Path (Get-Location).Path 'mods'))
    $candidates.Add((Get-Location).Path)
    if ($env:LOCALAPPDATA) { $candidates.Add((Join-Path $env:LOCALAPPDATA 'darner\mods')) }

    $best = $null
    $bestTime = [datetime]::MinValue
    foreach ($dir in $candidates) {
        if (-not $dir) { continue }
        if (-not (Test-Path -LiteralPath $dir)) { continue }
        foreach ($f in Get-ChildItem -LiteralPath $dir -Filter 'vicki-mod*.log' -File -ErrorAction SilentlyContinue) {
            if ($f.LastWriteTime -gt $bestTime) { $best = $f.FullName; $bestTime = $f.LastWriteTime }
        }
    }
    return $best
}

function Read-Lines {
    param([string]$File)
    $content = New-Object System.Collections.Generic.List[string]
    try {
        foreach ($l in (Get-Content -LiteralPath $File -Encoding UTF8 -ErrorAction Stop)) {
            $content.Add([string]$l)
        }
    } catch {
        # The game may still hold the log open; read a copy instead.
        $tmp = Join-Path $env:TEMP ('vicki-log-' + [guid]::NewGuid().ToString('N') + '.txt')
        try {
            Copy-Item -LiteralPath $File -Destination $tmp -Force
            foreach ($l in (Get-Content -LiteralPath $tmp -Encoding UTF8)) {
                $content.Add([string]$l)
            }
        } finally {
            if (Test-Path -LiteralPath $tmp) { Remove-Item -LiteralPath $tmp -Force -ErrorAction SilentlyContinue }
        }
    }
    return ,([string[]]$content.ToArray())
}

# The log puts "YYYY-MM-DD HH:MM:SS.mmm  " in front of every line (a few header
# lines have no stamp). Messages are matched on the unstamped text, while the
# report keeps the original lines with their timestamps.
function Strip-Stamp {
    param([string[]]$Lines)
    $out = New-Object System.Collections.Generic.List[string]
    foreach ($l in $Lines) {
        if ($null -eq $l) { $out.Add(''); continue }
        $s = [string]$l
        if ($s -match '^\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2}\.\d{3}\s+(.*)$') { $out.Add($Matches[1]) }
        else { $out.Add($s) }
    }
    return ,([string[]]$out.ToArray())
}

function Dedupe {
    param([string[]]$Lines, [int]$Cap)
    $seen = @{}
    $out = New-Object System.Collections.Generic.List[string]
    foreach ($l in $Lines) {
        if ($null -eq $l) { continue }
        $s = [string]$l
        $k = $s.ToLowerInvariant()
        if (-not $seen.ContainsKey($k)) {
            $seen[$k] = $true
            $out.Add($s)
            if ($out.Count -ge $Cap) { break }
        }
    }
    return ,([string[]]$out.ToArray())
}

# Original (stamped) lines whose message matches $Pattern, deduplicated.
function Pick {
    param([string[]]$Orig, [string[]]$Plain, [string]$Pattern, [int]$Cap)
    $picked = New-Object System.Collections.Generic.List[string]
    $n = [Math]::Min($Orig.Count, $Plain.Count)
    for ($i = 0; $i -lt $n; $i++) {
        if ($Plain[$i] -match $Pattern) { $picked.Add([string]$Orig[$i]) }
    }
    $pickedOut = Dedupe -Lines ([string[]]$picked.ToArray()) -Cap $Cap
    return ,([string[]]$pickedOut)
}

function Add-Section {
    param($Report, $Lines)
    foreach ($l in $Lines) {
        $Report.Add([string]$l)
    }
}

function Build-Report {
    param([string]$LogPath, [string[]]$Lines)

    $orig = [string[]]$Lines
    $plain = [string[]](Strip-Stamp -Lines $orig)

    $startup  = [string[]](Pick -Orig $orig -Plain $plain -Pattern 'game found at|Vicki Mod 0\.|hook (?:placed|NOT placed|not placed)|stays off|never looked|NOT found|signature|not 1\.0\.2\.1|menu ready|fault|the hooks were|hooks placed|every-frame hook runs|pre-loaded|skin: .*hook placed' -Cap 60)
    $metaped  = [string[]](Pick -Orig $orig -Plain $plain -Pattern '^metaped:' -Cap 40)
    $skin     = [string[]](Pick -Orig $orig -Plain $plain -Pattern '^skin:' -Cap 40)
    $decor    = [string[]](Pick -Orig $orig -Plain $plain -Pattern 'apply_decor' -Cap 10)
    $settings = [string[]](Pick -Orig $orig -Plain $plain -Pattern '^settings:' -Cap 10)
    $menu     = [string[]](Pick -Orig $orig -Plain $plain -Pattern '^menu:' -Cap 15)

    # 0.10.0: outfit / wardrobe-merge lines (Kerosene Wardrobe, game wardrobe, story outfits).
    $outfitAll = New-Object System.Collections.Generic.List[string]
    $n2 = [Math]::Min($orig.Count, $plain.Count)
    for ($i = 0; $i -lt $n2; $i++) {
        if ($plain[$i] -match 'story garments:|wears:|^finish:|pieces of look|hooks placed|every-frame hook runs') { $outfitAll.Add([string]$orig[$i]) }
    }
    $outfit = New-Object System.Collections.Generic.List[string]
    $startO = [Math]::Max(0, $outfitAll.Count - 100)
    for ($i = $startO; $i -lt $outfitAll.Count; $i++) { $outfit.Add([string]$outfitAll[$i]) }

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
    $compList = New-Object System.Collections.Generic.List[string]
    foreach ($e in ($counts.GetEnumerator() | Sort-Object Value -Descending)) {
        $compList.Add(('{0} x{1}' -f [string]$e.Key, [int]$e.Value))
    }

    # Auto summary: PASS/FAIL/WARN so a report can be judged before it is sent.
$sumHooks = 0; $sumBad = 0; $sumSkinOk = 0; $sumSkinBad = 0; $sumMerge = 0; $sumMergeSkip = 0
$sumKind1 = 0; $sumAuto = 0; $sumFrame = $false; $sumPreload = $false
$sumLow = New-Object System.Collections.Generic.List[string]
$sumMax = @{}
$sumCount = @{}
$sumLastPed = ''
$nAll = [Math]::Min($orig.Count, $plain.Count)
for ($i = 0; $i -lt $nAll; $i++) {
    $l = [string]$plain[$i]
    if ($l -match '(\d+) hooks placed') { $sumHooks = [Math]::Max($sumHooks, [int]$Matches[1]) } elseif ($l -match 'hooks placed') { $sumHooks = [Math]::Max($sumHooks, 1) }
    # Only failures of the critical hooks count: the research/test-12/test-13 watches are
    # optional and are expected not to place on some builds. 0.10.3: a whole word "fault"
    # (not "off by default", which the skin line says and which used to count as a problem).
    if ($l -match 'NOT placed|NOT found|the hooks were NOT placed|stays off|\bfault\b' -and $l -notmatch 'research:|test 12:|test 13:') { $sumBad++ }
    if ($l -match '^skin: .* hook placed') { $sumSkinOk++ }
    if ($l -match '^skin: .* NOT placed') { $sumSkinBad++ }
    if ($l -match 'auto discovered') { $sumAuto++ }
    if ($l -match 'merging its garments onto|garments kept') { $sumMerge++ }
    if ($l -match 'not merged, would keep|not merged in this build|would merge') { $sumMergeSkip++ }
    if ($l -match 'is left to the game') { $sumKind1++ }
    if ($l -match 'the every-frame hook runs') { $sumFrame = $true }
    if ($l -match 'pre-loaded') { $sumPreload = $true }
    if ($l -match '^metaped: ped=(0x[0-9A-Fa-f]+) comps=(\d+)') {
        $p = $Matches[1]
        $sumMax[$p] = [Math]::Max([int]$sumMax[$p], [int]$Matches[2])
        $sumCount[$p] = 1 + [int]$sumCount[$p]
        $sumLastPed = $p
    }
}
# A ped's first reading can be 1 component (before the game dresses it); a placeholder ped that is
# replaced at once (one reading, low, and another ped logged after it) is not a risk either. Only a
# ped that kept a low count across readings, or is the last ped seen, is a transparency risk.
foreach ($ped in $sumMax.Keys) {
    if ($sumMax[$ped] -lt 10 -and ([int]$sumCount[$ped] -ge 2 -or $ped -eq $sumLastPed) -and $sumLow.Count -lt 12) { $sumLow.Add(('{0} max comps={1}' -f $ped, $sumMax[$ped])) }
}
$sumVerdict = 'PASS'
if ($sumBad -gt 0 -or $sumSkinBad -gt 0 -or $sumHooks -eq 0) { $sumVerdict = 'FAIL' }
$report = New-Object System.Collections.Generic.List[string]

    $report.Add('Vicki Mod log report - generated ' + (Get-Date -Format 'yyyy-MM-dd HH:mm'))
    $report.Add('Log: ' + $LogPath)
    $report.Add('Lines: ' + $orig.Count)
    $report.Add('')

    $report.Add('== startup / hooks / settings ==')
    if ($startup.Count -eq 0) { $report.Add('(none)') } else { Add-Section $report $startup }
    $report.Add('')

    $report.Add('== outfit / wardrobe merge (last 100 lines) ==')
    if ($outfit.Count -eq 0) { $report.Add('(none)') } else { Add-Section $report ([string[]]$outfit.ToArray()) }
    $report.Add('')

    $report.Add('== metaped (unique ped lines) ==')
    if ($metaped.Count -eq 0) { $report.Add('(none - skin=diagnose may be off, or no ped components were read)') } else { Add-Section $report $metaped }
    $report.Add('')

    $report.Add('== unique components (cat:item, seen N times) ==')
    if ($compList.Count -eq 0) { $report.Add('(none)') } else { Add-Section $report $compList }
    $report.Add('')

    $report.Add('== skin ==')
    if ($skin.Count -eq 0) { $report.Add('(none)') } else { Add-Section $report $skin }
    $report.Add('')

    $report.Add('== apply_decor ==')
    if ($decor.Count -eq 0) { $report.Add('(none)') } else { Add-Section $report $decor }
    $report.Add('')

    $report.Add('== settings ==')
    if ($settings.Count -eq 0) { $report.Add('(none)') } else { Add-Section $report $settings }
    $report.Add('')

    $report.Add('== menu ==')

    if ($menu.Count -eq 0) { $report.Add('(none)') } else { Add-Section $report $menu }

    $report.Add('')




    $report.Add('== auto summary ==')
    $report.Add('hooks: ' + $(if ($sumHooks -gt 0) { "$sumHooks placed" } else { 'NOT FOUND' }) + $(if ($sumBad -gt 0) { "  <-- $sumBad problem line(s)" } else { '' }))
    $report.Add('skin hooks: ' + $(if ($sumSkinBad -eq 0) { "OK ($sumSkinOk placed)" } else { "FAIL ($sumSkinBad NOT placed)" }))
    $report.Add('every-frame hook: ' + $(if ($sumFrame) { 'running' } else { 'NOT seen' }) + '; preload: ' + $(if ($sumPreload) { 'OK' } else { 'NOT seen' }))
    $report.Add('wardrobe merge: ' + $(if ($sumMerge -gt 0) { "TRIGGERED ($sumMerge line(s))" } elseif ($sumMergeSkip -gt 0) { "skipped ($sumMergeSkip line(s); the outfit was not merged - wardrobe off, no garments, or failed)" } else { 'not triggered this session' }) + '; kind-1 pieces passed through: ' + $sumKind1)
    if ($sumAuto -gt 0) { $report.Add('tattoo auto-discovery: ' + $sumAuto + ' discover line(s)') }
    if ($sumLow.Count -gt 0) {
        $report.Add('LOW COMPONENT COUNT (possible transparency): ' + ($sumLow.ToArray() -join '; '))
        $sumVerdict = 'WARN'
    }
    $report.Add('verdict: ' + $sumVerdict)
    $report.Add('')

    return ($report -join "`r`n")
}

$logPath = Find-Log -Explicit $Path
if (-not $logPath) {
    Write-Host 'No vicki-mod.log found.' -ForegroundColor Yellow
    Write-Host ('Expected default path: ' + $DefaultLog)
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
