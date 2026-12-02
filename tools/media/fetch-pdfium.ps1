# Baixa o PDFium fixado (bblanchon/pdfium-binaries, BSD-3/Apache-2.0) para
# target/pdfium/pdfium.dll, conferindo o SHA-256 publicado. O recurso `pdfium`
# do coss-gpui carrega essa DLL da pasta do executável (`LoadLibraryExW` com
# LOAD_LIBRARY_SEARCH_APPLICATION_DIR) ou do caminho que o app passar; o
# build nunca baixa nada sozinho. Para trocar de versão: edite $release e
# $sha256 (o SHA vem da API de releases do GitHub, campo `digest`).
#
# Uso: tools/dev.ps1 pdfium [-Into PASTA]   (padrão: target/pdfium)
param([string]$Into)
$ErrorActionPreference = 'Stop'
$release = 'chromium/8193'
$sha256 = '7af887b8d1644395b5b2f536c67e58c8901e6cd5d3ae78b6d1aa94e6cb92017f'
# O SHA-256 da própria DLL dentro do arquivo: a cópia em disco é conferida a
# cada execução (uma DLL trocada depois da instalação não passa).
$dllSha256 = 'c77f05e64e9f096bf2f1259cb0223510463c895232e4aa4eca210a4f5c972341'
$root = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
$targetDir = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $root 'target' }
if (-not $Into) { $Into = Join-Path $targetDir 'pdfium' }
$dll = Join-Path $Into 'pdfium.dll'
$stamp = Join-Path $Into 'pdfium.version'
function Get-Sha256($path) { (Get-FileHash -Algorithm SHA256 $path).Hash.ToLowerInvariant() }
if ((Test-Path $dll) -and (Get-Sha256 $dll) -eq $dllSha256) {
    Write-Output "pdfium: $release já em $dll (SHA-256 conferido)"
    exit 0
}
New-Item -ItemType Directory -Force $Into | Out-Null
$archive = Join-Path $Into 'pdfium-win-x64.tgz'
$url = "https://github.com/bblanchon/pdfium-binaries/releases/download/$release/pdfium-win-x64.tgz"
Write-Output "pdfium: baixando $url"
Invoke-WebRequest -Uri $url -OutFile $archive -UseBasicParsing
$actual = Get-Sha256 $archive
if ($actual -ne $sha256) {
    Remove-Item $archive -Force
    Write-Output "FALHA pdfium: SHA-256 $actual diferente do fixado $sha256. Não use o arquivo; confira a release."
    exit 1
}
# Pasta de extração nova (nunca uma que já exista em -Into).
$unpack = Join-Path $Into ('unpack-' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory $unpack | Out-Null
# O tar do Windows (bsdtar): um GNU tar antes no PATH (Git Bash) lê `C:` como
# nome de servidor.
& (Join-Path $env:SystemRoot 'System32/tar.exe') -xzf $archive -C $unpack
if ($LASTEXITCODE -ne 0) {
    Remove-Item $unpack -Recurse -Force
    Remove-Item $archive -Force
    Write-Output 'FALHA pdfium: tar não extraiu o arquivo.'
    exit 1
}
$extracted = Join-Path $unpack 'bin/pdfium.dll'
if ((Get-Sha256 $extracted) -ne $dllSha256) {
    Remove-Item $unpack -Recurse -Force
    Remove-Item $archive -Force
    Write-Output 'FALHA pdfium: a DLL extraída não tem o SHA-256 fixado ($dllSha256).'
    exit 1
}
Copy-Item $extracted $dll -Force
Copy-Item (Join-Path $unpack 'LICENSE') (Join-Path $Into 'LICENSE.pdfium') -Force
Remove-Item $unpack -Recurse -Force
Remove-Item $archive -Force
Set-Content -Path $stamp -Value "$release $sha256 dll $dllSha256" -NoNewline
Write-Output ("pdfium: {0} em {1} ({2:N1} MB)" -f $release, $dll, ((Get-Item $dll).Length / 1MB))
