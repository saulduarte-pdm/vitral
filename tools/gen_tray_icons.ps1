# Genere les deux icones tray 32x32 RGBA brutes :
#   assets/tray-active-32.rgba  (structure grise #E8E8E8, montagnes bleues #3B82F6)
#   assets/tray-pause-32.rgba   (orange #EA580C sur fond transparent)
#
# Chaque fichier fait 4096 octets (32 * 32 * 4 canaux).
# Attention : LockBits de GDI+ livre du BGRA ; on permute R et B avant l'ecriture.
# Script idempotent : peut etre relance sans effet de bord.

Add-Type -AssemblyName System.Drawing

$root = Split-Path $PSScriptRoot -Parent
$assetsDir = Join-Path $root "assets"
if (-not (Test-Path $assetsDir)) {
    New-Item -ItemType Directory -Path $assetsDir | Out-Null
}

function New-TrayIcon {
    param(
        [System.Drawing.Color] $couleur,
        # Couleur des montagnes ; par defaut la meme que le reste (variante pause).
        [System.Drawing.Color] $couleurMontagnes = $couleur
    )

    $bmp = [System.Drawing.Bitmap]::new(32, 32, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
    $g.CompositingMode = [System.Drawing.Drawing2D.CompositingMode]::SourceOver

    # Fond transparent
    $g.Clear([System.Drawing.Color]::Transparent)

    $pen = [System.Drawing.Pen]::new($couleur, 2.0)
    $brush = [System.Drawing.SolidBrush]::new($couleur)
    $brushMontagnes = [System.Drawing.SolidBrush]::new($couleurMontagnes)

    # Ecran : rectangle arrondi de (2,3) a (30,22), trait 2px, coins rayon 4
    # DrawPath avec GraphicsPath pour les coins arrondis
    $gp = [System.Drawing.Drawing2D.GraphicsPath]::new()
    $x = 2; $y = 3; $w = 28; $h = 19; $r = 4
    $gp.AddArc($x, $y, $r * 2, $r * 2, 180, 90)
    $gp.AddArc($x + $w - $r * 2, $y, $r * 2, $r * 2, 270, 90)
    $gp.AddArc($x + $w - $r * 2, $y + $h - $r * 2, $r * 2, $r * 2, 0, 90)
    $gp.AddArc($x, $y + $h - $r * 2, $r * 2, $r * 2, 90, 90)
    $gp.CloseFigure()

    # Montagnes a l'interieur de l'ecran (avant le contour pour que le contour
    # soit au-dessus). Clipping sur la region interieure de l'ecran.
    $clipPath = [System.Drawing.Drawing2D.GraphicsPath]::new()
    $clipPath.AddRectangle([System.Drawing.Rectangle]::new($x + 1, $y + 1, $w - 2, $h - 2))
    $g.SetClip($clipPath)

    # Triangle 1 : sommets (6,20)(13,10)(20,20)
    $pts1 = @(
        [System.Drawing.PointF]::new(6, 20),
        [System.Drawing.PointF]::new(13, 10),
        [System.Drawing.PointF]::new(20, 20)
    )
    $g.FillPolygon($brushMontagnes, $pts1)

    # Triangle 2 : sommets (14,20)(19,13)(26,20)
    $pts2 = @(
        [System.Drawing.PointF]::new(14, 20),
        [System.Drawing.PointF]::new(19, 13),
        [System.Drawing.PointF]::new(26, 20)
    )
    $g.FillPolygon($brushMontagnes, $pts2)

    # Soleil : disque plein centre (23,9) rayon 2.5
    $g.FillEllipse($brush, [float](23 - 2.5), [float](9 - 2.5), [float]5.0, [float]5.0)

    $g.ResetClip()

    # Contour de l'ecran (par-dessus les montagnes)
    $g.DrawPath($pen, $gp)

    # Pied : trait vertical (16,22)-(16,26) epaisseur 2
    $g.DrawLine($pen, 16, 22, 16, 26)
    # Barre horizontale (12,26)-(20,26) epaisseur 2
    $g.DrawLine($pen, 12, 26, 20, 26)

    $g.Dispose()
    $pen.Dispose()
    $brush.Dispose()
    $brushMontagnes.Dispose()
    $gp.Dispose()
    $clipPath.Dispose()

    # Extraire les octets bruts et permuter R et B (GDI+ = BGRA, tray-icon attend RGBA)
    $rect = [System.Drawing.Rectangle]::new(0, 0, 32, 32)
    $data = $bmp.LockBits($rect, [System.Drawing.Imaging.ImageLockMode]::ReadOnly,
                           [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $bytes = [byte[]]::new(4096)
    [System.Runtime.InteropServices.Marshal]::Copy($data.Scan0, $bytes, 0, 4096)
    $bmp.UnlockBits($data)
    $bmp.Dispose()

    # Permutation B et R : indice 0=B 1=G 2=R 3=A -> sortie 0=R 1=G 2=B 3=A
    for ($i = 0; $i -lt 4096; $i += 4) {
        $b = $bytes[$i]
        $bytes[$i] = $bytes[$i + 2]   # R <- B
        $bytes[$i + 2] = $b           # B <- R
    }

    return $bytes
}

# Variante active : structure gris clair #E8E8E8, montagnes bleu #3B82F6
$colorActive = [System.Drawing.Color]::FromArgb(255, 0xE8, 0xE8, 0xE8)
$colorMontagnes = [System.Drawing.Color]::FromArgb(255, 0x3B, 0x82, 0xF6)
# Variante pause : tout en orange #EA580C
$colorPause  = [System.Drawing.Color]::FromArgb(255, 0xEA, 0x58, 0x0C)

$pathActive = Join-Path $assetsDir "tray-active-32.rgba"
$pathPause  = Join-Path $assetsDir "tray-pause-32.rgba"

$bytesActive = New-TrayIcon -couleur $colorActive -couleurMontagnes $colorMontagnes
[System.IO.File]::WriteAllBytes($pathActive, $bytesActive)
Write-Host "Ecrit : $pathActive ($($bytesActive.Length) octets)"

$bytesPause = New-TrayIcon -couleur $colorPause
[System.IO.File]::WriteAllBytes($pathPause, $bytesPause)
Write-Host "Ecrit : $pathPause ($($bytesPause.Length) octets)"
