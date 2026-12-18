# Windows SDK packaging only. Does not install a certificate or a package.
param(
    [ValidateSet('local','signpath','store-test','store')]
    [string] $Channel = 'local',
    [string] $Publisher = 'CN=Nacar'
)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$tools = Get-ChildItem (Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\bin\*\x64\makeappx.exe') |
    Sort-Object { [version]$_.Directory.Parent.Name } -Descending | Select-Object -First 1
if (!$tools) { throw 'Install Windows SDK with MakeAppx.' }
$build = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $root 'target' }
$stage = Join-Path $build ('package-' + [guid]::NewGuid().ToString('N'))
$layout = New-Item -ItemType Directory -Path $stage
$script = Join-Path $root 'scripts\check_msix.py'
$env:NACAR_LOCAL_PUBLISHER = $Publisher
$dest = & python $script stage $Channel $stage
if ($LASTEXITCODE -or !$dest) { throw 'Invalid package input' }
Add-Type -AssemblyName System.Drawing
$assets = New-Item -ItemType Directory -Path (Join-Path $layout.FullName 'Assets')
$image = [System.Drawing.Image]::FromFile((Join-Path $stage 'extension\128.png'))
try {
    foreach ($size in @{Small=44; Medium=150; Store=50}.GetEnumerator()) {
        $bmp = [System.Drawing.Bitmap]::new($image,[int]$size.Value,[int]$size.Value)
        try { $bmp.Save((Join-Path $assets.FullName ($size.Key + '.png')),[System.Drawing.Imaging.ImageFormat]::Png) }
        finally { $bmp.Dispose() }
    }
} finally { $image.Dispose() }
& $tools.FullName pack /o /d $stage /p $dest
if ($LASTEXITCODE) { throw 'MSIX validation failed' }
& python $script check $Channel $stage
if ($LASTEXITCODE) { throw 'MSIX content check failed' }
