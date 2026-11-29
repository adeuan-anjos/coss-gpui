# Captura somente a janela de um processo (PrintWindow com PW_RENDERFULLCONTENT),
# sem tocar no desktop, no mouse ou em outras janelas. Saída em pixels físicos.
# Carregado por capture-window.ps1 (uma captura), run-script.ps1 e
# capture-server.ps1 (muitas, sem recompilar o tipo a cada uma).
# -Client recorta só a área cliente (sem moldura e barra de título): pixel
# (x, y) da imagem = (x / escala, y / escala) em pixels lógicos do GPUI.
Add-Type -AssemblyName System.Drawing
if (-not ('CossParityWin' -as [type])) {
    Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class CossParityWin {
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr dc, uint flags);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr h, ref POINT p);
  public struct POINT { public int X, Y; }
  public struct RECT { public int Left, Top, Right, Bottom; }
}
"@
}
[void][CossParityWin]::SetProcessDPIAware()

function Save-CossWindowCapture([int]$ProcessId, [string]$Out, [switch]$Client) {
    $p = Get-Process -Id $ProcessId
    $h = $p.MainWindowHandle
    if ($h -eq [IntPtr]::Zero) { throw "o processo $ProcessId não tem janela" }
    $r = New-Object CossParityWin+RECT
    [void][CossParityWin]::GetWindowRect($h, [ref]$r)
    $w = $r.Right - $r.Left; $ht = $r.Bottom - $r.Top
    $bmp = New-Object System.Drawing.Bitmap $w, $ht
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $dc = $g.GetHdc()
    [void][CossParityWin]::PrintWindow($h, $dc, 2)
    $g.ReleaseHdc($dc); $g.Dispose()
    if ($Client) {
        $c = New-Object CossParityWin+RECT
        [void][CossParityWin]::GetClientRect($h, [ref]$c)
        $o = New-Object CossParityWin+POINT
        [void][CossParityWin]::ClientToScreen($h, [ref]$o)
        $rect = New-Object System.Drawing.Rectangle ($o.X - $r.Left), ($o.Y - $r.Top), $c.Right, $c.Bottom
        $crop = $bmp.Clone($rect, $bmp.PixelFormat)
        $bmp.Dispose(); $bmp = $crop
        $w = $c.Right; $ht = $c.Bottom
    }
    $bmp.Save($Out, [System.Drawing.Imaging.ImageFormat]::Png)
    $bmp.Dispose()
    "$w x $ht -> $Out"
}
