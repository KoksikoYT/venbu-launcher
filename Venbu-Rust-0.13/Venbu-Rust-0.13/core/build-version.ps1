param([Parameter(Mandatory=$true)][string]$Minecraft,[Parameter(Mandatory=$true)][string]$Yarn,[int]$JavaMajor=21)
$ErrorActionPreference='Stop'
if ($Minecraft -notmatch '^[a-zA-Z0-9.\-]+$') { throw 'Invalid version' }
& gradle -p $PSScriptRoot clean build "-Pmc=$Minecraft" "-Pyarn=$Yarn" "-PjavaMajor=$JavaMajor"
if ($LASTEXITCODE -ne 0) { throw 'Core compilation failed; this version needs a source adapter.' }
$root=Split-Path $PSScriptRoot -Parent
$dest=Join-Path $root 'target/release/core-versions'
New-Item -ItemType Directory -Force $dest | Out-Null
Copy-Item (Join-Path $PSScriptRoot 'build/libs/venbu-core-0.9.2.jar') (Join-Path $dest "venbu-core-$Minecraft.jar") -Force
