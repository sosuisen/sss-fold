# Builds the Windows installer target\wix\sss-fold-<Version>-x64.msi with WiX Toolset v3.
# Build the app first: cargo build --release -p sss-fold
param(
    [Parameter(Mandatory)]
    [ValidatePattern('^\d+\.\d+\.\d+$')]
    [string]$Version
)

$ErrorActionPreference = 'Stop'

function Find-WixTool([string]$Name) {
    if ($env:WIX) {
        $path = Join-Path $env:WIX "bin\$Name.exe"
        if (Test-Path $path) { return $path }
    }
    $command = Get-Command $Name -ErrorAction SilentlyContinue
    if ($command) { return $command.Source }
    throw "$Name.exe of WiX Toolset v3 was not found. Install WiX Toolset v3, or set the WIX variable."
}

$root = Split-Path -Parent $PSScriptRoot
$out = Join-Path $root 'target\wix'
$msi = Join-Path $out "sss-fold-$Version-x64.msi"
New-Item -ItemType Directory -Force $out | Out-Null

& (Find-WixTool 'candle') -nologo -arch x64 "-dVersion=$Version" "-dBinDir=$root\target\release" "-dRootDir=$root" -out "$out\" "$root\wix\main.wxs"
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

& (Find-WixTool 'light') -nologo -out $msi "$out\main.wixobj"
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Output $msi
