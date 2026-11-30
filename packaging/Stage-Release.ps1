param([Parameter(Mandatory=$true)][long]$RunId,[string]$Version='1.0.0')
$ErrorActionPreference='Stop'
$repo='MrVengance/venbu-launcher'
if ($Version -notmatch '^\d+\.\d+\.\d+$') {throw 'Invalid version'}
$raw=gh run view $RunId --repo $repo --json status,conclusion,headSha,headBranch,workflowName
if ($LASTEXITCODE -ne 0) {throw 'Cannot read CI run'}
$run=($raw -join "`n") | ConvertFrom-Json
if ($run.status -ne 'completed' -or $run.conclusion -ne 'success' -or $run.workflowName -ne 'Venbu Windows CI' -or $run.headBranch -ne 'develop/1.0') {throw 'Select a successful 1.0 candidate CI run'}
$tag="v$Version"
$stage=Join-Path ([System.IO.Path]::GetTempPath()) ('venbu-release-'+[guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory $stage | Out-Null
try {
 foreach ($name in @('venbu-windows-installer','venbu-release-ready','venbu-candidate-evidence')) {
  $dir=Join-Path $stage $name
  gh run download $RunId --repo $repo --name $name --dir $dir
  if ($LASTEXITCODE -ne 0) {throw "Cannot retrieve $name"}
 }
 $evidence=Get-Content (Join-Path $stage 'venbu-candidate-evidence/release-manifest.json') -Raw | ConvertFrom-Json
 if ($evidence.git_commit -ne $run.headSha -or [string]$evidence.run_id -ne [string]$RunId) {throw 'Candidate provenance mismatch'}
 $installer=Join-Path $stage "venbu-windows-installer/Venbu-Setup-$Version-x64.exe"
 $zip=Join-Path $stage 'venbu-release-ready/venbu-windows-x64.zip'
 $files=@($installer,"$installer.sha256",$zip,"$zip.sha256")
 foreach ($file in $files) {
  $record=@($evidence.artifacts | Where-Object {$_.name -eq [IO.Path]::GetFileName($file)})
  if ($record.Count -ne 1 -or !(Test-Path -LiteralPath $file -PathType Leaf)) {throw "Missing evidence for $file"}
  $actual=(Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash.ToLowerInvariant()
  if ($actual -ne $record[0].sha256 -or (Get-Item -LiteralPath $file).Length -ne $record[0].bytes) {throw "Hash/size mismatch: $file"}
 }
 $notes="Windows x64: download Venbu-Setup-$Version-x64.exe and run the installer. The ZIP is retained for portable installations and launcher updates. This is a draft candidate; publish only after the release checklist, publisher signing and external approvals are complete."
 gh release create $tag --repo $repo --draft --target $run.headSha --title "Venbu $Version" --notes $notes @files
 if ($LASTEXITCODE -ne 0) {throw 'Draft release creation failed; existing releases are never overwritten'}
} finally {Remove-Item -LiteralPath $stage -Recurse -Force}
