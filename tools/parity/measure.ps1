# Medições em uma captura PNG (pixels físicos).
#   colors : cores mais comuns, mais escura e mais clara numa região
#   span   : largura do trecho que passa do limiar numa linha (ex.: fundo do botão)
#   chroma : pixels coloridos (franjas de ClearType) numa região; o Chrome dá 0
#   crop   : recorte ampliado sem suavização, para olhar bordas e cantos
# Exemplos:
#   measure.ps1 colors -Path a.png -X 1300 -Y 800 -W 40 -H 40
#   measure.ps1 span   -Path a.png -Y 830 -X 900 -W 1000 -Threshold 200 -Scale 2
#   measure.ps1 chroma -Path a.png -X 1300 -Y 800 -W 200 -H 60
#   measure.ps1 crop   -Path a.png -X 1223 -Y 770 -W 320 -H 140 -Zoom 2 -Out c.png
param(
    [Parameter(Position = 0)][ValidateSet('colors', 'span', 'chroma', 'crop')][string]$Mode,
    [string]$Path,
    [int]$X = 0, [int]$Y = 0, [int]$W = 1, [int]$H = 1,
    [int]$Threshold = 200, [double]$Scale = 2.0, [int]$Zoom = 2, [string]$Out = ''
)
if (-not $Mode -or -not $Path) {
    foreach ($l in Get-Content $PSCommandPath) { if ($l -notmatch '^﻿?#') { break }; $l -replace '^﻿?# ?', '' }
    exit 2
}
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$img = New-Object System.Drawing.Bitmap $Path
try {
    switch ($Mode) {
        'colors' {
            $counts = @{}; $min = 999; $max = -1; $minC = ''; $maxC = ''
            for ($yy = $Y; $yy -lt $Y + $H; $yy++) { for ($xx = $X; $xx -lt $X + $W; $xx++) {
                $c = $img.GetPixel($xx, $yy); $k = '{0:x2}{1:x2}{2:x2}' -f $c.R, $c.G, $c.B
                $counts[$k] = 1 + [int]$counts[$k]; $l = $c.R + $c.G + $c.B
                if ($l -lt $min) { $min = $l; $minC = $k }; if ($l -gt $max) { $max = $l; $maxC = $k } } }
            $top = $counts.GetEnumerator() | Sort-Object Value -Descending | Select-Object -First 4 | ForEach-Object { "#$($_.Key) x$($_.Value)" }
            "mais comuns: $($top -join ', ') | mais escura #$minC | mais clara #$maxC"
        }
        'span' {
            $first = -1; $last = -1
            for ($xx = $X; $xx -lt $X + $W; $xx++) {
                $c = $img.GetPixel($xx, $Y)
                if (($c.R + $c.G + $c.B) / 3 -ge $Threshold) { if ($first -lt 0) { $first = $xx }; $last = $xx } }
            $n = $last - $first + 1
            "x $first..$last = $n px físicos = $([math]::Round($n / $Scale, 2)) px lógicos"
        }
        'chroma' {
            $n = 0; $peak = 0
            for ($yy = $Y; $yy -lt $Y + $H; $yy++) { for ($xx = $X; $xx -lt $X + $W; $xx++) {
                $c = $img.GetPixel($xx, $yy)
                $s = [math]::Max($c.R, [math]::Max($c.G, $c.B)) - [math]::Min($c.R, [math]::Min($c.G, $c.B))
                if ($s -gt 12) { $n++ }; if ($s -gt $peak) { $peak = $s } } }
            "pixels coloridos: $n, croma máximo: $peak"
        }
        'crop' {
            if (-not $Out) { throw '-Out é obrigatório no modo crop' }
            $c = New-Object System.Drawing.Bitmap ($W * $Zoom), ($H * $Zoom)
            $g = [System.Drawing.Graphics]::FromImage($c)
            $g.InterpolationMode = 'NearestNeighbor'; $g.PixelOffsetMode = 'Half'
            $g.DrawImage($img, (New-Object System.Drawing.Rectangle 0, 0, ($W * $Zoom), ($H * $Zoom)),
                (New-Object System.Drawing.Rectangle $X, $Y, $W, $H), [System.Drawing.GraphicsUnit]::Pixel)
            $g.Dispose(); $c.Save($Out); $c.Dispose(); "recorte -> $Out"
        }
    }
} finally { $img.Dispose() }
