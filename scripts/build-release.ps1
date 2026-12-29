param(
    [string]$QtDir = "C:/Qt/6.10.3/msvc2022_64",
    [string]$IsccPath = ""
)

$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

$manifest = Get-Content -Raw (Join-Path $root "Cargo.toml")
$match = [regex]::Match($manifest, '(?ms)^\[workspace\.package\].*?^version\s*=\s*"([^"]+)"')
if (-not $match.Success) {
    throw "Could not read workspace version from Cargo.toml"
}
$version = $match.Groups[1].Value

$qtBin = Join-Path $QtDir "bin"
$qmake = Join-Path $qtBin "qmake.exe"
$windeployqt = Join-Path $qtBin "windeployqt.exe"
foreach ($tool in @($qmake, $windeployqt)) {
    if (-not (Test-Path $tool)) {
        throw "Qt tool not found: $tool"
    }
}

$env:QMAKE = $qmake
$env:PATH = "$qtBin;$env:PATH"

cargo clean -p provider-gui --release
if ($LASTEXITCODE -ne 0) { throw "cargo clean failed" }

cargo build --release -p provider-gui
if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }

$exe = Join-Path $root "target/release/provider-gui.exe"
$dist = Join-Path $root "dist/provider-gui"
if (Test-Path $dist) {
    Remove-Item -Path $dist -Recurse -Force
}
New-Item -ItemType Directory -Path $dist -Force | Out-Null
Copy-Item -Path $exe -Destination (Join-Path $dist "provider-gui.exe")

& $windeployqt --release --compiler-runtime --qmldir (Join-Path $root "crates/provider-gui/qml") --no-translations (Join-Path $dist "provider-gui.exe")
if ($LASTEXITCODE -ne 0) { throw "windeployqt failed" }

# windeployqt only copies the VC runtime when it can find the Visual Studio redist directory.
foreach ($dll in @("vcruntime140.dll", "vcruntime140_1.dll", "msvcp140.dll", "msvcp140_1.dll", "msvcp140_2.dll", "concrt140.dll")) {
    $src = Join-Path $env:SystemRoot "System32/$dll"
    if (Test-Path $src) {
        Copy-Item -Path $src -Destination (Join-Path $dist $dll) -Force
    }
}
foreach ($dll in @("vcruntime140.dll", "msvcp140.dll")) {
    if (-not (Test-Path (Join-Path $dist $dll))) {
        throw "Missing VC runtime DLL: $dll"
    }
}

$zip = Join-Path $root "dist/provider-gui-v$version-windows-x64.zip"
if (Test-Path $zip) {
    Remove-Item -Path $zip -Force
}
Compress-Archive -Path (Join-Path $dist "*") -DestinationPath $zip -Force

Write-Host "Created $zip"

function Find-Iscc {
    param([string]$Explicit)
    if ($Explicit) {
        if (-not (Test-Path $Explicit)) { throw "ISCC not found: $Explicit" }
        return (Resolve-Path $Explicit).Path
    }
    $candidates = @(
        (Join-Path $env:LOCALAPPDATA "Programs/Inno Setup 6/ISCC.exe"),
        (Join-Path ${env:ProgramFiles(x86)} "Inno Setup 6/ISCC.exe"),
        (Join-Path $env:ProgramFiles "Inno Setup 6/ISCC.exe")
    )
    foreach ($candidate in $candidates) {
        if ($candidate -and (Test-Path $candidate)) { return $candidate }
    }
    $cmd = Get-Command iscc.exe -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    return $null
}

$iscc = Find-Iscc $IsccPath
if ($iscc) {
    $iss = Join-Path $root "scripts/provider-tui.iss"
    $setup = Join-Path $root "dist/provider-tui-setup-v$version-windows-x64.exe"
    if (Test-Path $setup) {
        Remove-Item -Path $setup -Force
    }
    & $iscc "/DAppVersion=$version" $iss
    if ($LASTEXITCODE -ne 0) { throw "ISCC failed" }
    Write-Host "Created $setup"
} else {
    Write-Warning "Inno Setup 6 (ISCC.exe) not found; skipping installer. Install Inno Setup 6 or pass -IsccPath."
}
