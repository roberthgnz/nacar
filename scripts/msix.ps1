# Package the local ZIP built by scripts/release.py. No registration or trust changes.
param([string] $Publisher = "CN=Nacar")
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$version = (Get-Content (Join-Path $root 'extension\manifest.json') -Raw -Encoding UTF8 | ConvertFrom-Json).version_name
if ($version -notmatch '^\d+\.\d+\.\d+(-[a-z0-9.]+)?$') { throw 'Invalid version' }
$archive = Join-Path $root "dist\Nacar-v$version-windows-x64.zip"
$dest = Join-Path $root "dist\Nacar-v$version-unsigned.msix"
$tools = Get-ChildItem (Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\bin\*\x64\makeappx.exe') |
  Sort-Object FullName -Descending | Select-Object -First 1
if (!$tools) { throw 'Install Windows SDK with MakeAppx.' }
$build = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $root 'target' }
$stage = Join-Path $build ('package-' + [guid]::NewGuid().ToString('N'))
$null = New-Item -ItemType Directory -Path $stage
Add-Type -AssemblyName System.IO.Compression.FileSystem
Add-Type -AssemblyName System.Drawing
[System.IO.Compression.ZipFile]::ExtractToDirectory($archive,$stage)
$layout = Join-Path $stage 'Nacar'
[xml] $manifest = Get-Content (Join-Path $root 'packaging\AppxManifest.xml') -Raw -Encoding utf8
$manifest.Package.Identity.Publisher = $Publisher
$manifest.Save((Join-Path $layout 'AppxManifest.xml'))
$assets = New-Item -ItemType Directory -Path (Join-Path $layout 'Assets')
$image = [System.Drawing.Image]::FromFile((Join-Path $layout 'extension\128.png'))
try {
  foreach ($size in @{Small=44; Medium=150; Store=50}.GetEnumerator()) {
    $bmp = [System.Drawing.Bitmap]::new($image,[int]$size.Value,[int]$size.Value)
    try { $bmp.Save((Join-Path $assets.FullName ($size.Key + '.png')),[System.Drawing.Imaging.ImageFormat]::Png) }
    finally { $bmp.Dispose() }
  }
} finally { $image.Dispose() }
& $tools.FullName pack /o /d $layout /p $dest
if ($LASTEXITCODE) { throw 'MSIX validation failed' }
& python (Join-Path $root 'scripts\check_msix.py') $Publisher
if ($LASTEXITCODE) { throw 'MSIX content check failed' }
Write-Output "Unsigned MSIX created at $dest"
