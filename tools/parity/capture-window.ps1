# Captura somente a janela de um processo (ver capture-lib.ps1).
# Uso: capture-window.ps1 -ProcessId 1234 -Out caminho.png [-Client]
param([Parameter(Mandatory)][int]$ProcessId, [Parameter(Mandatory)][string]$Out, [switch]$Client)
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'capture-lib.ps1')
Save-CossWindowCapture -ProcessId $ProcessId -Out $Out -Client:$Client
