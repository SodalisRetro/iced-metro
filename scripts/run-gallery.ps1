param(
    [switch]$Release,
    [switch]$TinySkia,
    [string]$Page = "",
    [string]$Locale = "",
    [string]$Theme = "",
    [string]$Screenshot = ""
)

$ErrorActionPreference = "Stop"

if ($TinySkia) {
    $env:ICED_BACKEND = "tiny-skia"
}

$cargoArgs = @("run", "--example", "gallery", "--all-features")
if ($Release) {
    $cargoArgs += "--release"
}

$appArgs = @()
if ($Page) { $appArgs += @("--page", $Page) }
if ($Locale) { $appArgs += @("--locale", $Locale) }
if ($Theme) { $appArgs += @("--theme", $Theme) }
if ($Screenshot) { $appArgs += @("--screenshot", $Screenshot) }

if ($appArgs.Count -gt 0) {
    $cargoArgs += "--"
    $cargoArgs += $appArgs
}

function Invoke-CargoDirect {
    & cargo @cargoArgs
    exit $LASTEXITCODE
}

if (Get-Command "link.exe" -ErrorAction SilentlyContinue) {
    Invoke-CargoDirect
}

$vcvars = $null
$vswhere = "C:\Program Files (x86)\Microsoft Visual Studio\Installer\vswhere.exe"
if (Test-Path $vswhere) {
    $installPath = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
    if ($installPath) {
        $candidate = Join-Path $installPath "VC\Auxiliary\Build\vcvars64.bat"
        if (Test-Path $candidate) {
            $vcvars = $candidate
        }
    }
}

if (-not $vcvars) {
    $fallbacks = @(
        "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat",
        "C:\Program Files\Microsoft Visual Studio\2022\Community\VC\Auxiliary\Build\vcvars64.bat",
        "C:\Program Files\Microsoft Visual Studio\2022\Professional\VC\Auxiliary\Build\vcvars64.bat",
        "C:\Program Files\Microsoft Visual Studio\2022\Enterprise\VC\Auxiliary\Build\vcvars64.bat"
    )
    foreach ($candidate in $fallbacks) {
        if (Test-Path $candidate) {
            $vcvars = $candidate
            break
        }
    }
}

if (-not $vcvars) {
    Write-Error "Could not locate link.exe or Visual Studio 2022 vcvars64.bat."
    exit 1
}

$escapedArgs = ($cargoArgs | ForEach-Object {
    if ($_ -match '\s') { '"' + $_ + '"' } else { $_ }
}) -join ' '

$cmdLine = '"' + $vcvars + '" >nul && cargo ' + $escapedArgs
cmd /c $cmdLine
exit $LASTEXITCODE
