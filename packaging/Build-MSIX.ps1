param(
 [Parameter(Mandatory=$true)][string]$PackageDir,
 [Parameter(Mandatory=$true)][string]$OutputDir,
 [Parameter(Mandatory=$true)][string]$Version,
 [Parameter(Mandatory=$true)][string]$IdentityName,
 [Parameter(Mandatory=$true)][string]$Publisher,
 [string]$PublisherDisplayName='Venbu'
)
$ErrorActionPreference='Stop'
if ($Version -notmatch '^\d+\.\d+\.\d+$' -or ($Version.Split('.') | Where-Object {[int]$_ -gt 65535})) { throw 'Invalid version' }
if ($IdentityName -notmatch '^[A-Za-z0-9.-]{3,50}$' -or !$Publisher.StartsWith('CN=')) { throw 'Invalid identity' }
$PackageDir=(Resolve-Path $PackageDir).Path
New-Item -ItemType Directory -Force $OutputDir | Out-Null
$OutputDir=(Resolve-Path $OutputDir).Path
$stage=Join-Path ([System.IO.Path]::GetTempPath()) ('venbu-msix-'+[guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory $stage | Out-Null
try {
 Copy-Item (Join-Path $PackageDir 'venbu-launcher.exe') $stage
 Copy-Item (Join-Path $PackageDir 'core-versions') $stage -Recurse
 $assets=New-Item -ItemType Directory (Join-Path $stage 'Assets')
 Add-Type -AssemblyName System.Drawing
 function New-Logo([string]$Name,[int]$Width,[int]$Height) {
  $bitmap=[Drawing.Bitmap]::new($Width,$Height)
  $g=[Drawing.Graphics]::FromImage($bitmap)
  $brush=[Drawing.SolidBrush]::new([Drawing.Color]::FromArgb(190,165,255))
  try {
   $g.Clear([Drawing.Color]::FromArgb(16,18,26))
   $g.SmoothingMode=[Drawing.Drawing2D.SmoothingMode]::AntiAlias
   $cx=$Width/2.0; $cy=$Height/2.0; $s=[Math]::Min($Width,$Height)
   $points=[Drawing.PointF[]]@(
     [Drawing.PointF]::new($cx-$s*.30,$cy-$s*.27),
     [Drawing.PointF]::new($cx-$s*.14,$cy-$s*.27),
     [Drawing.PointF]::new($cx,$cy+$s*.06),
     [Drawing.PointF]::new($cx+$s*.14,$cy-$s*.27),
     [Drawing.PointF]::new($cx+$s*.30,$cy-$s*.27),
     [Drawing.PointF]::new($cx,$cy+$s*.34))
   $g.FillPolygon($brush,$points)
   $bitmap.Save((Join-Path $assets.FullName $Name),[Drawing.Imaging.ImageFormat]::Png)
  } finally { $brush.Dispose();$g.Dispose();$bitmap.Dispose() }
 }
 New-Logo 'StoreLogo.png' 50 50
 New-Logo 'Square150x150Logo.png' 150 150
 New-Logo 'Square44x44Logo.png' 44 44
 $name=[Security.SecurityElement]::Escape($IdentityName)
 $pub=[Security.SecurityElement]::Escape($Publisher)
 $display=[Security.SecurityElement]::Escape($PublisherDisplayName)
 $xml=@"
<?xml version="1.0" encoding="utf-8"?>
<Package xmlns="http://schemas.microsoft.com/appx/manifest/foundation/windows10" xmlns:uap="http://schemas.microsoft.com/appx/manifest/uap/windows10" xmlns:rescap="http://schemas.microsoft.com/appx/manifest/foundation/windows10/restrictedcapabilities" IgnorableNamespaces="uap rescap">
 <Identity Name="$name" Publisher="$pub" Version="$Version.0" ProcessorArchitecture="x64"/>
 <Properties><DisplayName>Venbu Launcher</DisplayName><PublisherDisplayName>$display</PublisherDisplayName><Logo>Assets\StoreLogo.png</Logo><Description>Independent launcher for Minecraft Java Edition.</Description></Properties>
 <Dependencies><TargetDeviceFamily Name="Windows.Desktop" MinVersion="10.0.19041.0" MaxVersionTested="10.0.26100.0"/></Dependencies>
 <Resources><Resource Language="pl-pl"/><Resource Language="en-us"/></Resources>
 <Applications><Application Id="Venbu" Executable="venbu-launcher.exe" EntryPoint="Windows.FullTrustApplication"><uap:VisualElements DisplayName="Venbu Launcher" Description="Independent launcher for Minecraft Java Edition" BackgroundColor="#10121A" Square150x150Logo="Assets\Square150x150Logo.png" Square44x44Logo="Assets\Square44x44Logo.png"/></Application></Applications>
 <Capabilities><rescap:Capability Name="runFullTrust"/></Capabilities>
</Package>
"@
 $xml | Set-Content (Join-Path $stage 'AppxManifest.xml') -Encoding utf8
 $sdk=Join-Path ${env:ProgramFiles(x86)} 'Windows Kits/10/bin'
 $make=Get-ChildItem $sdk -Directory | Sort-Object Name -Descending | ForEach-Object {Join-Path $_.FullName 'x64/makeappx.exe'} | Where-Object {Test-Path $_} | Select-Object -First 1
 if (!$make) {throw 'Windows SDK MakeAppx.exe missing'}
 $dest=Join-Path $OutputDir "Venbu-$Version-x64-unsigned.msix"
 & $make pack /d $stage /p $dest /o
 if ($LASTEXITCODE -ne 0) {throw 'MSIX packaging failed'}
 $hash=(Get-FileHash $dest -Algorithm SHA256).Hash.ToLowerInvariant()
 "$hash  $([IO.Path]::GetFileName($dest))" | Set-Content "$dest.sha256" -Encoding ascii
} finally { Remove-Item -LiteralPath $stage -Recurse -Force }
