# Captura somente a janela de um processo (ver capture-lib.ps1).
# Uso: capture-window.ps1 -ProcessId 1234 -Out caminho.png [-Client]
param([int]$ProcessId, [string]$Out, [switch]$Client)
if (-not $ProcessId -or -not $Out) {
    foreach ($l in Get-Content $PSCommandPath) { if ($l -notmatch '^﻿?#') { break }; $l -replace '^﻿?# ?', '' }
    exit 2
}
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'capture-lib.ps1')
Save-CossWindowCapture -ProcessId $ProcessId -Out $Out -Client:$Client
