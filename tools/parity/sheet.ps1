# Folha de conferência: captura cada âncora de uma página, recorta o centro do
# preview e monta tudo numa imagem só (uma por tema).
# O recorte assume a janela padrão da documentação (1440 x 900 lógicos) a 200%:
# com a âncora no topo, o centro do preview fica em (1383, 840) físicos.
# Uso: sheet.ps1 -Page Button -Anchors 'Default','Outline' -Theme dark
param(
    [string]$Page = 'Button',
    [string[]]$Anchors,
    [ValidateSet('light', 'dark')][string]$Theme = 'dark',
    [int]$CenterX = 1383, [int]$CenterY = 840, [int]$CellW = 560, [int]$CellH = 150, [int]$Columns = 4
)
if (-not $Anchors) {
    foreach ($l in Get-Content $PSCommandPath) { if ($l -notmatch '^﻿?#') { break }; $l -replace '^﻿?# ?', '' }
    exit 2
}
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$root = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
$dir = Join-Path $root 'target\parity'
$rows = [math]::Ceiling($Anchors.Count / $Columns)
$sheet = New-Object System.Drawing.Bitmap ($CellW * $Columns), (($CellH + 36) * $rows)
$g = [System.Drawing.Graphics]::FromImage($sheet)
$g.Clear([System.Drawing.Color]::Gray)
$font = New-Object System.Drawing.Font 'Segoe UI', 12
$i = 0
foreach ($a in $Anchors) {
    $name = "sheet-$Page-$Theme-$i"
    & (Join-Path $PSScriptRoot 'shot.ps1') -Name $name -Page $Page -Anchor $a -Theme $Theme | Out-Null
    $img = [System.Drawing.Image]::FromFile((Join-Path $dir "$name.png"))
    $src = New-Object System.Drawing.Rectangle ($CenterX - $CellW / 2), ($CenterY - $CellH / 2), $CellW, $CellH
    $x = ($i % $Columns) * $CellW; $y = [math]::Floor($i / $Columns) * ($CellH + 36)
    $g.DrawString($a, $font, [System.Drawing.Brushes]::White, $x + 6, $y + 6)
    $g.DrawImage($img, (New-Object System.Drawing.Rectangle $x, ($y + 36), $CellW, $CellH), $src, [System.Drawing.GraphicsUnit]::Pixel)
    $img.Dispose(); $i++
}
$g.Dispose()
$out = Join-Path $dir "sheet-$Page-$Theme.png"
$sheet.Save($out, [System.Drawing.Imaging.ImageFormat]::Png)
$sheet.Dispose()
$out
