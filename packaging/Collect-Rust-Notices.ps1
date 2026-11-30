param([string]$Output='src/resolved_notices.txt')
$ErrorActionPreference='Stop'
$raw = & cargo metadata --format-version 1 --locked --filter-platform x86_64-pc-windows-msvc
if ($LASTEXITCODE -ne 0) {throw 'cargo metadata failed'}
$meta = ($raw -join "`n") | ConvertFrom-Json
$report = [Text.StringBuilder]::new()
[void]$report.AppendLine('Resolved Rust dependency license metadata and available source notices. This report is not a legal compliance determination.')
foreach ($pkg in ($meta.packages | Sort-Object name,version)) {
 if (!$pkg.source) {continue}
 [void]$report.AppendLine("`n===== $($pkg.name) $($pkg.version) | $($pkg.license) =====")
 $dir=Split-Path -Parent $pkg.manifest_path
 $files=@(Get-ChildItem -LiteralPath $dir -File | Where-Object {$_.Name -match '^(LICENSE|LICENCE|COPYING|NOTICE|COPYRIGHT)([._-].*)?$'})
 if ($pkg.license_file) {
  $explicit=Join-Path $dir $pkg.license_file
  if (Test-Path -LiteralPath $explicit -PathType Leaf) {$files+=Get-Item -LiteralPath $explicit}
 }
 foreach ($file in ($files | Sort-Object FullName -Unique)) {
  if ($file.Length -gt 1048576) {[void]$report.AppendLine("Notice too large: $($file.Name)");continue}
  [void]$report.AppendLine("--- $($file.Name) ---")
  [void]$report.AppendLine([IO.File]::ReadAllText($file.FullName))
 }
}
[IO.File]::WriteAllText((Join-Path (Get-Location) $Output),$report.ToString(),[Text.UTF8Encoding]::new($false))
