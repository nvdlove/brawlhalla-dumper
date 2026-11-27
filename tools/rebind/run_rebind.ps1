<#
.SYNOPSIS
    Rebind dumper offsets to the currently installed Brawlhalla build.

.DESCRIPTION
    End-to-end pipeline:
      1. extract the gameplay ABC from BrawlhallaAir.swf (no game running needed)
      2. analyze it with the dumper binary
      3. decompile it with FFDec
      4. align against the last known-good build and emit a rebind profile

    Steps 1-3 are skipped when -AbcPath / -AnalysisPath / -As3Dir are supplied,
    which is how a cached run re-emits without paying the ~7 minute decompile.

.EXAMPLE
    .\run_rebind.ps1
    .\run_rebind.ps1 -AbcPath ..\..\work\current\gameplay_current.abc `
                     -AnalysisPath ..\..\work\current\abc_analysis_current.json `
                     -As3Dir ..\..\work\current\as3\scripts -OutDir ..\..\work\rebind_check
#>
[CmdletBinding()]
param(
    [string]$GameDir = "",
    [string]$DumperExe = (Join-Path $PSScriptRoot "..\..\target\release\brawlhalla-dumper.exe"),
    [string]$FfdecExe = (Join-Path $PSScriptRoot "..\..\audit\ffdec-26.2.1\ffdec-cli.exe"),
    [string]$PrevProfile = (Join-Path $PSScriptRoot "..\..\output\redump_20260825_scramble\entity_layout_profile.json"),
    [string]$PrevAs3Dir = (Join-Path $PSScriptRoot "..\..\output\redump_20260825_scramble\as3\scripts"),
    [string]$LegacyAs3Dir = (Join-Path $PSScriptRoot "..\..\output\scratch\phase4e\all_as\scripts"),
    [string]$PrevAbcAnalysis = (Join-Path $PSScriptRoot "..\..\output\redump_20260825_scramble\abc_dump.json"),
    [string]$OutDir = (Join-Path $PSScriptRoot "..\..\output\rebind_$(Get-Date -Format yyyyMMdd)"),
    [string]$BuildId = "",
    [string]$GameSwzSha256 = "",
    [string]$AbcPath = "",
    [string]$AnalysisPath = "",
    [string]$As3Dir = ""
)

$ErrorActionPreference = 'Stop'
function Fail($msg) { Write-Host "ERROR: $msg" -ForegroundColor Red; exit 1 }
function Step($msg) { Write-Host "==> $msg" -ForegroundColor Cyan }

if (-not (Test-Path $PrevProfile)) { Fail "previous profile not found: $PrevProfile" }
if (-not (Test-Path $PrevAs3Dir)) { Fail "previous AS3 dir not found: $PrevAs3Dir" }

# --- 1. game dir + ABC -------------------------------------------------------
if (-not $AbcPath) {
    if (-not $GameDir) {
        $steam = (Get-ItemProperty 'HKCU:\Software\Valve\Steam' -ErrorAction SilentlyContinue).SteamPath
        $candidates = @(
            (Join-Path $steam 'steamapps\common\Brawlhalla'),
            'D:\games\SteamLibrary\steamapps\common\Brawlhalla',
            'D:\SteamLibrary\steamapps\common\Brawlhalla',
            'C:\Program Files (x86)\Steam\steamapps\common\Brawlhalla'
        ) | Where-Object { $_ -and (Test-Path $_) }
        if (-not $candidates) { Fail "cannot find Brawlhalla; pass -GameDir" }
        $GameDir = $candidates[0]
    }
    Write-Host "game dir: $GameDir"
    $swf = Join-Path $GameDir 'BrawlhallaAir.swf'
    if (-not (Test-Path $swf)) { Fail "not found: $swf" }

    Step "extracting gameplay ABC from BrawlhallaAir.swf"
    New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
    $AbcPath = Join-Path $OutDir 'gameplay.abc'
    $AbcSwf = Join-Path $OutDir 'gameplay.swf'
    python (Join-Path $PSScriptRoot 'rebind.py') extract --swf $swf --out $AbcPath --emit-swf $AbcSwf
    if ($LASTEXITCODE -ne 0) { Fail "extract failed" }
    $As3Dir = Join-Path $OutDir 'as3'
    $reuseSwf = $AbcSwf
} else {
    Write-Host "using supplied ABC: $AbcPath"
    if (-not (Test-Path $AbcPath)) { Fail "ABC not found: $AbcPath" }
    $reuseSwf = Join-Path (Split-Path $AbcPath -Parent) 'gameplay.swf'
    if (-not $As3Dir) { Fail "-As3Dir is required when -AbcPath is supplied" }
}

# --- 2. analyze --------------------------------------------------------------
if (-not $AnalysisPath) {
    Step "analyzing ABC with $DumperExe"
    if (-not (Test-Path $DumperExe)) { Fail "dumper binary not found: $DumperExe (cargo build --release --bin brawlhalla-dumper)" }
    $AnalysisPath = Join-Path $OutDir 'abc_analysis.json'
    & $DumperExe analyze-abc --input $AbcPath --out $AnalysisPath
    if ($LASTEXITCODE -ne 0) { Fail "analyze-abc failed" }
} else {
    Write-Host "using supplied analysis: $AnalysisPath"
    if (-not (Test-Path $AnalysisPath)) { Fail "analysis not found: $AnalysisPath" }
}

# --- 3. decompile ------------------------------------------------------------
if (-not (Test-Path $As3Dir) -or -not (Get-ChildItem $As3Dir -Recurse -Filter '*.as' -ErrorAction SilentlyContinue)) {
    Step "decompiling with FFDec (several minutes)"
    if (-not (Test-Path $FfdecExe)) { Fail "FFDec not found: $FfdecExe" }
    New-Item -ItemType Directory -Force -Path $As3Dir | Out-Null
    & $FfdecExe -export script $As3Dir $reuseSwf | Out-Null
    if ($LASTEXITCODE -ne 0) { Fail "FFDec export failed" }
}
$asCount = (Get-ChildItem $As3Dir -Recurse -Filter '*.as' | Measure-Object).Count
Write-Host "decompiled classes: $asCount"

# --- 4. align + emit ---------------------------------------------------------
if (-not $BuildId -and $GameDir -and (Test-Path $GameDir)) {
    $manifest = Get-ChildItem -Path (Split-Path $GameDir -Parent) -Filter 'appmanifest_291550.acf' -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($manifest) {
        $hit = Select-String -Path $manifest.FullName -Pattern '"buildid"\s+"(\d+)"' | Select-Object -First 1
        if ($hit) { $BuildId = $hit.Matches[0].Groups[1].Value }
    }
}
if (-not $BuildId) { $BuildId = "unknown" }
Write-Host "build id: $BuildId"

if (-not $GameSwzSha256 -and $GameDir -and (Test-Path $GameDir)) {
    $swzPath = Join-Path $GameDir 'Game.swz'
    if (Test-Path $swzPath) {
        $GameSwzSha256 = (Get-FileHash $swzPath -Algorithm SHA256).Hash.ToLower()
        Write-Host "game.swz: $($GameSwzSha256.Substring(0,16))..."
    }
}

Step "aligning and emitting rebind profile"
$profileOut = Join-Path $OutDir 'entity_layout_profile.json'
$emitArgs = @(
    (Join-Path $PSScriptRoot 'rebind.py'), 'emit',
    '--abc-analysis', $AnalysisPath,
    '--prev-profile', $PrevProfile,
    '--prev-as3-dir', $PrevAs3Dir,
    '--current-as3-dir', $As3Dir,
    '--buildid', $BuildId,
    '--out', $profileOut
)
if ($LegacyAs3Dir -and (Test-Path $LegacyAs3Dir)) {
    $emitArgs += @('--legacy-as3-dir', $LegacyAs3Dir)
} else {
    Write-Host "warning: legacy AS3 dir missing; running single-chain" -ForegroundColor Yellow
}
if ($PrevAbcAnalysis -and (Test-Path $PrevAbcAnalysis)) {
    $emitArgs += @('--prev-abc-analysis', $PrevAbcAnalysis)
} else {
    Write-Host "warning: previous ABC analysis missing; HeroType/InputController not carried" -ForegroundColor Yellow
}
if ($GameSwzSha256) {
    $emitArgs += @('--game-swz-sha256', $GameSwzSha256)
}
python @emitArgs
if ($LASTEXITCODE -ne 0) { Fail "emit failed" }

# --- 5. validate -------------------------------------------------------------
Step "validating emitted profile"
python -c @"
import json, sys
p = json.load(open(r'$profileOut', encoding='utf-8'))
s = p['summary']
assert s['fields_total'] >= 30, s
assert s['unresolved'] == 0, s
bad = [f for f in p['fields'] if not f['two_chain_agreement']]
print('fields', s['fields_total'], 'agree', s['two_chain_agree'], 'disagree', len(bad))
for f in bad:
    print('  review:', f['semantic'], f['new_offset_hex'], f['new_type'],
          'A=', f['chain_a_confidence'], 'B=', f['chain_b_confidence'])
"@
if ($LASTEXITCODE -ne 0) { Fail "profile validation failed" }

Write-Host ""
Write-Host "profile written: $profileOut" -ForegroundColor Green
Write-Host "next: carry the offsets into src\live\runtime\entity_layout.rs, then confirm with a live ce-rebind"
