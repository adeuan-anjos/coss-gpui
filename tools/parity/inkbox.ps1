# Caixa da "tinta" numa região: menor retângulo com pixels que diferem da cor
# de fundo (a do canto superior esquerdo da região) em mais de -Tolerance por
# canal. Mede onde o texto ou o ícone começa de fato, em pixels físicos.
#   inkbox.ps1 -Path a.png -X 1190 -Y 985 -W 120 -H 40
param(
    [string]$Path,
    [int]$X, [int]$Y, [int]$W, [int]$H,
    [int]$Tolerance = 6
)
if (-not $Path) {
    foreach ($l in Get-Content $PSCommandPath) { if ($l -notmatch '^﻿?#') { break }; $l -replace '^﻿?# ?', '' }
    exit 2
}
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$bmp = [System.Drawing.Bitmap]::FromFile((Resolve-Path $Path))
try {
    $bg = $bmp.GetPixel($X, $Y)
    $minX = [int]::MaxValue; $minY = [int]::MaxValue; $maxX = -1; $maxY = -1
    for ($j = $Y; $j -lt $Y + $H; $j++) {
        for ($i = $X; $i -lt $X + $W; $i++) {
            $c = $bmp.GetPixel($i, $j)
            if ([Math]::Abs($c.R - $bg.R) -gt $Tolerance -or [Math]::Abs($c.G - $bg.G) -gt $Tolerance -or [Math]::Abs($c.B - $bg.B) -gt $Tolerance) {
                if ($i -lt $minX) { $minX = $i }; if ($i -gt $maxX) { $maxX = $i }
                if ($j -lt $minY) { $minY = $j }; if ($j -gt $maxY) { $maxY = $j }
            }
        }
    }
    if ($maxX -lt 0) { 'sem tinta'; return }
    '{0},{1} -> {2},{3}  ({4} x {5})' -f $minX, $minY, $maxX, $maxY, ($maxX - $minX + 1), ($maxY - $minY + 1)
} finally {
    $bmp.Dispose()
}
