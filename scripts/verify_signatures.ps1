# Run on a clean Windows runner after comparing the binaries with unsigned inputs.
$ErrorActionPreference = 'Stop'
$tool = Get-ChildItem (Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\bin\*\x64\signtool.exe') |
    Sort-Object { [version]$_.Directory.Parent.Name } -Descending | Select-Object -First 1
if (!$tool -or $env:SIGNPATH_CERT_SHA256 -notmatch '^[a-fA-F0-9]{64}$') { throw 'Missing SDK or signer pin' }
foreach ($file in @('dist/checked/Nacar.exe','dist/checked/puente.exe','returned/Nacar.msix')) {
    & $tool.FullName verify /pa /all /tw /v $file
    if ($LASTEXITCODE -ne 0) { throw "Invalid signature or missing timestamp on $file" }
    if ($file.EndsWith('.msix')) {
        Add-Type -AssemblyName System.Security.Cryptography.Pkcs
        $archive = [IO.Compression.ZipFile]::OpenRead((Resolve-Path $file).Path)
        try {
            $data = [IO.MemoryStream]::new()
            $archive.GetEntry('AppxSignature.p7x').Open().CopyTo($data)
            $cms = [Security.Cryptography.Pkcs.SignedCms]::new()
            $cms.Decode([byte[]]$data.ToArray()[4..($data.Length-1)])
            if ($cms.SignerInfos.Count -ne 1) { throw 'Expected a single MSIX signer' }
            $cert = $cms.SignerInfos[0].Certificate
        } finally { $archive.Dispose() }
    } else {
        $signature = Get-AuthenticodeSignature -LiteralPath $file
        if ($signature.Status -ne 'Valid' -or !$signature.TimeStamperCertificate) { throw 'Invalid PE signature' }
        $cert = $signature.SignerCertificate
    }
    if (!$cert -or $cert.GetCertHashString([Security.Cryptography.HashAlgorithmName]::SHA256) -ne $env:SIGNPATH_CERT_SHA256) {
        throw "Unexpected signing certificate on $file"
    }
}
