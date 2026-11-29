# Servidor de capturas para tools/parity/docs-server.mjs: lê da entrada padrão
# linhas `PID<TAB>CAMINHO.png`, captura a área cliente da janela do processo
# (capture-lib.ps1) e responde `ok` ou `error MOTIVO`, uma linha por pedido.
# O tipo de captura é compilado uma vez só (cada capture-window.ps1 levava
# perto de 1 s para iniciar o PowerShell e compilar).
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'capture-lib.ps1')
[Console]::Out.WriteLine('ready')
while ($null -ne ($line = [Console]::In.ReadLine())) {
    $processId, $out = $line -split "`t", 2
    try {
        [void](Save-CossWindowCapture -ProcessId ([int]$processId) -Out $out -Client)
        [Console]::Out.WriteLine('ok')
    } catch {
        [Console]::Out.WriteLine("error $($_.Exception.Message -replace '\s+', ' ')")
    }
}
