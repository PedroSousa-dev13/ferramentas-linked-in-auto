#Requires -Version 5.1
<#
.SYNOPSIS
    Gera o ícone da app: tile azul (#0A66C2, cantos redondos ~22%) com uma
    mala branca e um visto vazado na cor do tile.

.DESCRIPTION
    Escreve três ficheiros na pasta do -OutFile:
      - <OutFile> (padrão assets\icon.ico) com 16, 24, 32, 48, 64, 128 e 256 px
      - icon.png (512 px)
      - icon-64.png (64 px, usado na janela/barra de tarefas via with_icon)

    Não usa o logótipo "in" do LinkedIn (marca registada).

.EXAMPLE
    ./scripts/make-icon.ps1
#>
param(
    [string]$OutFile = (Join-Path (Split-Path -Parent $PSScriptRoot) 'assets\icon.ico')
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing

$TileColor = [System.Drawing.Color]::FromArgb(255, 0x0A, 0x66, 0xC2)
$SymbolColor = [System.Drawing.Color]::White

function Add-RoundedRect {
    param($Path, [single]$X, [single]$Y, [single]$W, [single]$H, [single]$R)
    $r = [math]::Min($R, [math]::Min($W, $H) / 2.0)
    $d = $r * 2
    $Path.AddArc($X, $Y, $d, $d, 180, 90)
    $Path.AddArc($X + $W - $d, $Y, $d, $d, 270, 90)
    $Path.AddArc($X + $W - $d, $Y + $H - $d, $d, $d, 0, 90)
    $Path.AddArc($X, $Y + $H - $d, $d, $d, 90, 90)
    $Path.CloseFigure()
}

function New-IconBitmap {
    param([int]$Size)

    $bmp = New-Object System.Drawing.Bitmap($Size, $Size, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
    $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
    $g.Clear([System.Drawing.Color]::Transparent)

    $s = [single]$Size
    $inset = [single]($Size * 0.03)
    $tileSide = $s - 2 * $inset
    $tileRadius = [single]($tileSide * 0.22)

    # Tile azul de cantos redondos.
    $tile = New-Object System.Drawing.Drawing2D.GraphicsPath
    Add-RoundedRect $tile $inset $inset $tileSide $tileSide $tileRadius
    $tileBrush = New-Object System.Drawing.SolidBrush($TileColor)
    $g.FillPath($tileBrush, $tile)
    $tileBrush.Dispose()

    # Asa da mala (contorno branco por trás do corpo).
    $handlePenWidth = [single][math]::Max(1.15, $s * 0.075)
    $handlePen = New-Object System.Drawing.Pen($SymbolColor, $handlePenWidth)
    $handlePen.LineJoin = [System.Drawing.Drawing2D.LineJoin]::Round
    $handle = New-Object System.Drawing.Drawing2D.GraphicsPath
    Add-RoundedRect $handle ([single]($s * 0.365)) ([single]($s * 0.235)) ([single]($s * 0.27)) ([single]($s * 0.20)) ([single]($s * 0.055))
    $g.DrawPath($handlePen, $handle)
    $handle.Dispose()
    $handlePen.Dispose()

    # Corpo da mala (branco sólido).
    $body = New-Object System.Drawing.Drawing2D.GraphicsPath
    Add-RoundedRect $body ([single]($s * 0.19)) ([single]($s * 0.38)) ([single]($s * 0.62)) ([single]($s * 0.42)) ([single]($s * 0.095))
    $symbolBrush = New-Object System.Drawing.SolidBrush($SymbolColor)
    $g.FillPath($symbolBrush, $body)
    $body.Dispose()
    $symbolBrush.Dispose()

    # Visto vazado na cor do tile, dentro do corpo.
    $checkPenWidth = [single][math]::Max(1.15, $s * 0.075)
    $checkPen = New-Object System.Drawing.Pen($TileColor, $checkPenWidth)
    $checkPen.StartCap = [System.Drawing.Drawing2D.LineCap]::Round
    $checkPen.EndCap = [System.Drawing.Drawing2D.LineCap]::Round
    $checkPen.LineJoin = [System.Drawing.Drawing2D.LineJoin]::Round
    $points = @(
        (New-Object System.Drawing.PointF([single]($s * 0.355), [single]($s * 0.600))),
        (New-Object System.Drawing.PointF([single]($s * 0.455), [single]($s * 0.700))),
        (New-Object System.Drawing.PointF([single]($s * 0.640), [single]($s * 0.505)))
    )
    $g.DrawLines($checkPen, $points)
    $checkPen.Dispose()
    $tile.Dispose()
    $g.Dispose()

    return $bmp
}

function Get-PngBytes {
    param([int]$Size)
    $bmp = New-IconBitmap -Size $Size
    $ms = New-Object System.IO.MemoryStream
    $bmp.Save($ms, [System.Drawing.Imaging.ImageFormat]::Png)
    $bmp.Dispose()
    $bytes = $ms.ToArray()
    $ms.Dispose()
    return ,$bytes
}

$dir = Split-Path -Parent $OutFile
if ($dir -and -not (Test-Path $dir)) {
    New-Item -ItemType Directory -Path $dir -Force | Out-Null
}

# 1. PNGs para a janela (with_icon) e uso geral.
$icon512 = Get-PngBytes -Size 512
$icon64 = Get-PngBytes -Size 64
$png512 = Join-Path $dir 'icon.png'
$png64 = Join-Path $dir 'icon-64.png'
[System.IO.File]::WriteAllBytes($png512, $icon512)
[System.IO.File]::WriteAllBytes($png64, $icon64)

# 2. ICO multi-resolução (frames PNG, suportado desde o Windows Vista).
$sizes = @(16, 24, 32, 48, 64, 128, 256)
$images = @()
foreach ($size in $sizes) {
    $images += [pscustomobject]@{ Size = $size; Bytes = (Get-PngBytes -Size $size) }
}

$stream = New-Object System.IO.MemoryStream
$writer = New-Object System.IO.BinaryWriter($stream)
$writer.Write([UInt16]0)
$writer.Write([UInt16]1)
$writer.Write([UInt16]$images.Count)

$offset = 6 + (16 * $images.Count)
foreach ($img in $images) {
    $dim = if ($img.Size -ge 256) { 0 } else { $img.Size }
    $writer.Write([Byte]$dim)
    $writer.Write([Byte]$dim)
    $writer.Write([Byte]0)
    $writer.Write([Byte]0)
    $writer.Write([UInt16]1)
    $writer.Write([UInt16]32)
    $writer.Write([UInt32]$img.Bytes.Length)
    $writer.Write([UInt32]$offset)
    $offset += $img.Bytes.Length
}
foreach ($img in $images) {
    $writer.Write($img.Bytes)
}
$writer.Flush()
[System.IO.File]::WriteAllBytes($OutFile, $stream.ToArray())
$writer.Dispose()
$stream.Dispose()

Write-Host "Ícone criado: $OutFile"
Write-Host "PNG 512 criado: $png512"
Write-Host "PNG 64 criado: $png64"
