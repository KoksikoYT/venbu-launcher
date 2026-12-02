param(
  [Parameter(Mandatory=$true)][ValidateSet('1.20.6','1.21','1.21.1','1.21.2','1.21.3','1.21.4')][string]$Minecraft,
  [switch]$CacheHit
)
$ErrorActionPreference = 'Stop'
$builtJar = Join-Path (Get-Location).Path 'core/build/libs/venbu-core-1.0.1.jar'
$cacheDir = Join-Path (Get-Location).Path 'ci-core-cache'
$cacheJar = Join-Path $cacheDir 'venbu-core.jar'
$checksum = Join-Path $cacheDir 'venbu-core.sha256'
if ($CacheHit) {
  if (!(Test-Path -LiteralPath $cacheJar -PathType Leaf) -or !(Test-Path -LiteralPath $checksum -PathType Leaf)) { throw 'Incomplete Core cache; use rebuild_core to force a new build' }
  $expected = (Get-Content -LiteralPath $checksum -Raw).Trim()
  if ($expected -notmatch '^[a-fA-F0-9]{64}$' -or (Get-FileHash -LiteralPath $cacheJar -Algorithm SHA256).Hash -ne $expected) { throw 'Core cache checksum mismatch; use rebuild_core to force a new build' }
  $jar = $cacheJar
} else {
  $jar = $builtJar
}
if (!(Test-Path -LiteralPath $jar -PathType Leaf)) { throw 'Required Core JAR missing' }
Add-Type -AssemblyName System.IO.Compression.FileSystem
$zip = [IO.Compression.ZipFile]::OpenRead($jar)
try {
  $entry = $zip.GetEntry('fabric.mod.json')
  if (!$entry) { throw 'Missing Fabric metadata' }
  $reader = [IO.StreamReader]::new($entry.Open())
  try { $meta = $reader.ReadToEnd() | ConvertFrom-Json } finally { $reader.Dispose() }
  if ($meta.id -ne 'venbu_core' -or $meta.version -ne '1.0.1' -or $meta.depends.minecraft -ne $Minecraft) { throw 'Incorrect Core version metadata' }
  $configEntry = $zip.GetEntry('venbu.mixins.json')
  if (!$configEntry) { throw 'Missing Core mixin config' }
  $reader = [IO.StreamReader]::new($configEntry.Open())
  try { $config = $reader.ReadToEnd() | ConvertFrom-Json } finally { $reader.Dispose() }
  if ($config.package -ne 'pl.venbu.core.mixin' -or $config.plugin -ne 'pl.venbu.core.CoreMixinPlugin') { throw 'Mixin package must not include runtime helpers or plugin' }
  $allowed = @('RenderMixin','DebugHudMixin','ChunkUploadMixin','WorldRenderScopeMixin')
  if (@($config.client).Count -ne $allowed.Count -or @($config.client | Where-Object { $_ -notin $allowed }).Count -ne 0) { throw 'Unexpected mixin list' }
  foreach ($class in $allowed) {
    if (!$zip.GetEntry("pl/venbu/core/mixin/$class.class") -or $zip.GetEntry("pl/venbu/core/$class.class")) { throw "Incorrect mixin location: $class" }
  }
  foreach ($class in @('AdaptivePolicy','FrameController','AdaptiveGuard','ModulePolicy','MetricsReporter','ChunkUploadBudget','CoreMixinPlugin','RenderProfiler','MemoryMonitor','OptionOverride')) {
    if (!$zip.GetEntry("pl/venbu/core/$class.class")) { throw "Missing helper $class" }
  }
  foreach ($entry in $zip.Entries) {
    if ($entry.FullName -match '^pl/venbu/core/mixin/(.+)\.class$' -and $Matches[1] -notin $allowed) { throw "Non-mixin class in reserved package: $($entry.FullName)" }
  }
} finally { $zip.Dispose() }
if ($CacheHit) {
  New-Item -ItemType Directory -Force (Split-Path -Parent $builtJar) | Out-Null
  Copy-Item -LiteralPath $cacheJar -Destination $builtJar -Force
} else {
  New-Item -ItemType Directory -Force $cacheDir | Out-Null
  Copy-Item -LiteralPath $builtJar -Destination $cacheJar -Force
  (Get-FileHash -LiteralPath $cacheJar -Algorithm SHA256).Hash.ToLowerInvariant() | Set-Content -LiteralPath $checksum -Encoding ascii
}
New-Item -ItemType Directory -Force ci-core | Out-Null
Copy-Item -LiteralPath $builtJar -Destination "ci-core/venbu-core-$Minecraft.jar" -Force
