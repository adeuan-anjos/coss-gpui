# Recorta uma captura na escala original (sem reduzir: o detalhe fino fica),
# para olhar só o trecho que importa. Uma captura inteira custa milhares de
# tokens de imagem; um recorte de 560 × 420 custa ~300.
# Uso: tools/dev.ps1 crop -Path target/parity/X.png -Id ID [-Pad 8]
#        (caixa do exemplo pelo X.bounds que o `shot` do roteiro grava)
#      tools/dev.ps1 crop -Path target/parity/X.png -Rect x,y,w,h
#        (px lógicos da janela, como no .bounds e no `measure`)
# Grava X-crop-ID.png ao lado e imprime o caminho, o tamanho e os tokens.
param([string]$Path, [string]$Id = '', [double[]]$Rect = @(), [int]$Pad = 8, [string]$Out = '')
if (-not $Path -or (-not $Id -and $Rect.Count -ne 4)) {
    foreach ($l in Get-Content $PSCommandPath) { if ($l -notmatch '^﻿?#') { break }; $l -replace '^﻿?# ?', '' }
    exit 2
}
$ErrorActionPreference = 'Stop'
$Path = (Resolve-Path $Path).Path
if ($Id) {
    $boundsFile = [IO.Path]::ChangeExtension($Path, '.bounds')
    if (-not (Test-Path $boundsFile)) { Write-Output ('FALHA sem {0}: capture com o passo "shot NOME" de um roteiro (tools/dev.ps1 run), que grava as caixas, ou use -Rect' -f $boundsFile); exit 1 }
    $line = Get-Content $boundsFile | Where-Object { ($_ -split ' ')[0] -eq $Id } | Select-Object -First 1
    if (-not $line) { Write-Output ("FALHA '{0}' não está em {1}. Ids: {2}" -f $Id, $boundsFile, ((Get-Content $boundsFile | ForEach-Object { ($_ -split ' ')[0] }) -join ', ')); exit 1 }
    $Rect = @(($line -split ' ')[1..4] | ForEach-Object { [double]$_ })
}
Add-Type -AssemblyName System.Drawing
$img = [Drawing.Bitmap]::FromFile($Path)
try {
    # A captura está em px do dispositivo; o .bounds em px lógicos (janela de 1440).
    $scale = $img.Width / 1440
    $x = [math]::Max(0, [int][math]::Floor(($Rect[0] - $Pad) * $scale))
    $y = [math]::Max(0, [int][math]::Floor(($Rect[1] - $Pad) * $scale))
    $w = [math]::Min($img.Width - $x, [int][math]::Ceiling(($Rect[2] + 2 * $Pad) * $scale))
    $h = [math]::Min($img.Height - $y, [int][math]::Ceiling(($Rect[3] + 2 * $Pad) * $scale))
    if ($w -le 0 -or $h -le 0) { Write-Output "FALHA o trecho ($($Rect -join ', ')) está fora da captura ($($img.Width) x $($img.Height)): traga-o à vista (reset/-Anchor) antes do shot"; exit 1 }
    $crop = $img.Clone([Drawing.Rectangle]::new($x, $y, $w, $h), $img.PixelFormat)
    $tag = if ($Id) { $Id -replace '[^\w-]', '_' } else { "$x-$y" }
    if (-not $Out) { $Out = Join-Path (Split-Path $Path) ("{0}-crop-{1}.png" -f [IO.Path]::GetFileNameWithoutExtension($Path), $tag) }
    $crop.Save($Out, [Drawing.Imaging.ImageFormat]::Png)
    $crop.Dispose()
} finally { $img.Dispose() }
# Custo de imagem do Claude: ~largura × altura / 750; acima de ~1600 tokens a
# imagem é reduzida antes de chegar ao modelo e perde o detalhe fino.
$tokens = [math]::Ceiling($w * $h / 750)
$note = if ($tokens -gt 1600) { ': grande demais, será reduzida; recorte menos (-Rect) para ver detalhe' } else { '' }
Write-Output ("{0} ({1} x {2} px, ~{3} tokens{4})" -f $Out, $w, $h, $tokens, $note)
