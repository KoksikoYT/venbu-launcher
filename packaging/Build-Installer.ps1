param([Parameter(Mandatory=$true)][string]$PackageDir,[Parameter(Mandatory=$true)][string]$OutputDir,[Parameter(Mandatory=$true)][string]$Version,[Parameter(Mandatory=$true)][string]$IconPath)
$ErrorActionPreference='Stop'
if ($Version -notmatch '^\d+\.\d+\.\d+$') { throw 'Invalid version' }
$PackageDir=(Resolve-Path $PackageDir).Path
$IconPath=(Resolve-Path $IconPath).Path
if (!(Test-Path (Join-Path $PackageDir 'venbu-launcher.exe'))) { throw 'Missing launcher' }
foreach ($mc in @('1.20.6','1.21','1.21.1','1.21.2','1.21.3','1.21.4')) {
 if (!(Test-Path (Join-Path $PackageDir "core-versions/venbu-core-$mc.jar"))) { throw "Missing Core $mc" }
}
New-Item -ItemType Directory -Force $OutputDir | Out-Null
$OutputDir=(Resolve-Path $OutputDir).Path
$iscc=Get-Command ISCC.exe -ErrorAction SilentlyContinue
if ($iscc) {$compiler=$iscc.Source} else {$compiler=Join-Path ${env:ProgramFiles(x86)} 'Inno Setup 6/ISCC.exe'}
if (!(Test-Path $compiler)) { throw 'Install Inno Setup 6 from its official publisher before building' }
& $compiler "/DAppVersion=$Version" "/DPackageDir=$PackageDir" "/DOutputDir=$OutputDir" "/DIconPath=$IconPath" (Join-Path $PSScriptRoot 'venbu.iss')
if ($LASTEXITCODE -ne 0) { throw 'Inno Setup compilation failed' }
$exe=Join-Path $OutputDir "Venbu-Setup-$Version-x64.exe"
if (!(Test-Path $exe)) { throw 'Installer missing' }
$hash=(Get-FileHash $exe -Algorithm SHA256).Hash.ToLowerInvariant()
"$hash  Venbu-Setup-$Version-x64.exe" | Set-Content "$exe.sha256" -Encoding ascii
