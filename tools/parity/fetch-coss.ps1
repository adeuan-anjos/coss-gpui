# Cópia local do coss ui em target/coss-src (clone parcial: o que o porte lê,
# o registro `public/r` e as páginas `.mdx`). Use pelo ponto de entrada:
#   tools/dev.ps1 coss -Fetch          no commit do tools/parity/coss-manifest.txt
#                                       (o mesmo que as travas de classes usam)
#   tools/dev.ps1 coss -Update         último commit do main e manifesto novo
#                                       (atualização deliberada do upstream: as
#                                       travas passam a cobrar as classes novas)
#   tools/parity/fetch-coss.ps1 -Rev <sha>   um commit fixo, com manifesto novo
param([switch]$Update, [string]$Rev = '')
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$dest = Join-Path $root 'target/coss-src'
$manifest = Join-Path $root 'tools/parity/coss-manifest.txt'
$pinned = ((Get-Content $manifest -TotalCount 1) -replace '^sha ', '').Trim()
if (-not (Test-Path $dest)) {
    git clone --quiet --depth 1 --filter=blob:none --sparse https://github.com/cosscom/ui $dest
    if ($LASTEXITCODE) { throw 'git clone falhou (rede?)' }
}
git -C $dest sparse-checkout set --no-cone /apps/ui/registry/ /apps/ui/registry.json /apps/ui/public/r/ /apps/ui/app/chat/ /apps/ui/content/docs/ /packages/ui/src/styles/
$want = if ($Update) { '' } elseif ($Rev) { $Rev } else { $pinned }
if ($want) {
    if ((git -C $dest rev-parse HEAD) -ne $want) {
        git -C $dest fetch --quiet --depth 1 origin $want
        git -C $dest checkout --quiet FETCH_HEAD
    }
} else {
    git -C $dest fetch --quiet --depth 1 origin main
    git -C $dest checkout --quiet FETCH_HEAD
}
$head = git -C $dest rev-parse HEAD
if ($head -ne $pinned) {
    Push-Location $root
    try { node tools/parity/coss-manifest.mjs $dest } finally { Pop-Location }
    Write-Output "coss em $($head.Substring(0, 7)) (manifesto regenerado: rode tools/dev.ps1 full; as travas cobram as classes novas)"
} else {
    Write-Output "coss em $($head.Substring(0, 7)) (commit do manifesto) em target/coss-src"
}
