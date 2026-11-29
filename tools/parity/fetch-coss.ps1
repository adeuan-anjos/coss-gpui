# Clone parcial do coss ui em target/coss-src (só o que o porte lê) e
# regeneração de tools/parity/coss-manifest.txt.
#   tools/parity/fetch-coss.ps1            # último commit do main
#   tools/parity/fetch-coss.ps1 -Rev <sha> # um commit fixo
param([string]$Rev = '')
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$dest = Join-Path $root 'target/coss-src'
if (-not (Test-Path $dest)) {
    git clone --depth 1 --filter=blob:none --sparse https://github.com/cosscom/ui $dest
    if ($LASTEXITCODE) { throw 'git clone falhou' }
}
git -C $dest sparse-checkout set apps/ui/registry apps/ui/app/chat apps/ui/content/docs packages/ui/src/styles
if ($Rev) {
    git -C $dest fetch --depth 1 origin $Rev
    git -C $dest checkout --quiet FETCH_HEAD
} else {
    git -C $dest pull --quiet --depth 1
}
Push-Location $root
try { node tools/parity/coss-manifest.mjs $dest } finally { Pop-Location }
