# Perfil de cores ao longo de uma linha ou coluna de uma captura: imprime cada
# trecho de pixels iguais (posição física, comprimento e cor). Serve para
# achar bordas, alturas e larguras exatas sem depender de limiar.
#   profile.ps1 -Path a.png -Y 1003 -X 1100 -Length 600          (linha)
#   profile.ps1 -Path a.png -X 1200 -Y 950 -Length 120 -Vertical (coluna)
# -MinRun esconde trechos menores (anti-aliasing de texto, por exemplo).
param(
    [string]$Path,
    [int]$X = 0, [int]$Y = 0, [int]$Length = 100,
    [switch]$Vertical,
    [int]$MinRun = 1
)
if (-not $Path) {
    foreach ($l in Get-Content $PSCommandPath) { if ($l -notmatch '^﻿?#') { break }; $l -replace '^﻿?# ?', '' }
    exit 2
}
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$bmp = [System.Drawing.Bitmap]::FromFile((Resolve-Path $Path))
try {
    $runs = New-Object System.Collections.Generic.List[object]
    $start = 0; $prev = $null
    for ($i = 0; $i -le $Length; $i++) {
        $hex = $null
        if ($i -lt $Length) {
            $px = if ($Vertical) { $bmp.GetPixel($X, $Y + $i) } else { $bmp.GetPixel($X + $i, $Y) }
            $hex = '#{0:x2}{1:x2}{2:x2}' -f $px.R, $px.G, $px.B
        }
        if ($hex -ne $prev) {
            if ($null -ne $prev -and ($i - $start) -ge $MinRun) {
                $pos = if ($Vertical) { $Y + $start } else { $X + $start }
                $runs.Add(('{0,5} +{1,-4} {2}' -f $pos, ($i - $start), $prev))
            }
            $start = $i; $prev = $hex
        }
    }
    $runs | ForEach-Object { $_ }
} finally {
    $bmp.Dispose()
}
