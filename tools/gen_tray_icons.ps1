# Genere les icones de l'application :
#   assets/tray-active-32.rgba  (structure grise #E8E8E8, montagnes bleues #3B82F6)
#   assets/tray-pause-32.rgba   (orange #EA580C sur fond transparent)
#   assets/icon-64.rgba         (meme dessin que tray-active, 64x64, RGBA brut)
#   assets/icon.ico             (multi-tailles 16/32/48/64/256, entrees PNG)
#
# Tray : chaque fichier fait 4096 octets (32 * 32 * 4 canaux).
# icon-64.rgba : 16384 octets (64 * 64 * 4 canaux).
# Attention : LockBits de GDI+ livre du BGRA ; on permute R et B avant l'ecriture.
# Script idempotent : peut etre relance sans effet de bord.

Add-Type -AssemblyName System.Drawing

$root = Split-Path $PSScriptRoot -Parent
$assetsDir = Join-Path $root "assets"
if (-not (Test-Path $assetsDir)) {
    New-Item -ItemType Directory -Path $assetsDir | Out-Null
}

# Dessine le logo (ecran + montagnes + soleil) dans un bitmap de taille quelconque.
# Les coordonnees de reference sont calibrees pour 32x32 ; a l'echelle taille/32.
# Retourne un [System.Drawing.Bitmap] non dispose (l'appelant en prend la charge).
function New-LogoBitmap {
    param(
        [int]   $taille,
        [System.Drawing.Color] $couleur,
        [System.Drawing.Color] $couleurMontagnes = $couleur
    )

    $s = $taille / 32.0   # facteur d'echelle

    $bmp = [System.Drawing.Bitmap]::new($taille, $taille, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
    $g.CompositingMode = [System.Drawing.Drawing2D.CompositingMode]::SourceOver
    $g.Clear([System.Drawing.Color]::Transparent)

    # Trait proportionnel (2px a 32x32, 4px a 64x64)
    $traitW = [float](2.0 * $s)
    $pen = [System.Drawing.Pen]::new($couleur, $traitW)
    $brush = [System.Drawing.SolidBrush]::new($couleur)
    $brushMontagnes = [System.Drawing.SolidBrush]::new($couleurMontagnes)

    # Ecran : rectangle arrondi de (2,3) a (30,22), rayon 4 (reference 32x32)
    $x = [float](2 * $s); $y = [float](3 * $s)
    $w = [float](28 * $s); $h = [float](19 * $s)
    $r = [float](4 * $s)

    $gp = [System.Drawing.Drawing2D.GraphicsPath]::new()
    $gp.AddArc($x, $y, $r * 2, $r * 2, 180, 90)
    $gp.AddArc($x + $w - $r * 2, $y, $r * 2, $r * 2, 270, 90)
    $gp.AddArc($x + $w - $r * 2, $y + $h - $r * 2, $r * 2, $r * 2, 0, 90)
    $gp.AddArc($x, $y + $h - $r * 2, $r * 2, $r * 2, 90, 90)
    $gp.CloseFigure()

    # Clipping interieur pour les montagnes
    $clipPath = [System.Drawing.Drawing2D.GraphicsPath]::new()
    $clipPath.AddRectangle([System.Drawing.RectangleF]::new($x + 1, $y + 1, $w - 2, $h - 2))
    $g.SetClip($clipPath)

    # Triangle 1 : (6,20)(13,10)(20,20) a l'echelle
    $pts1 = @(
        [System.Drawing.PointF]::new([float](6 * $s),  [float](20 * $s)),
        [System.Drawing.PointF]::new([float](13 * $s), [float](10 * $s)),
        [System.Drawing.PointF]::new([float](20 * $s), [float](20 * $s))
    )
    $g.FillPolygon($brushMontagnes, $pts1)

    # Triangle 2 : (14,20)(19,13)(26,20) a l'echelle
    $pts2 = @(
        [System.Drawing.PointF]::new([float](14 * $s), [float](20 * $s)),
        [System.Drawing.PointF]::new([float](19 * $s), [float](13 * $s)),
        [System.Drawing.PointF]::new([float](26 * $s), [float](20 * $s))
    )
    $g.FillPolygon($brushMontagnes, $pts2)

    # Soleil : disque plein centre (23,9) rayon 2.5 a l'echelle
    $sr = [float](2.5 * $s)
    $g.FillEllipse($brush, [float](23 * $s) - $sr, [float](9 * $s) - $sr, $sr * 2, $sr * 2)

    $g.ResetClip()

    # Contour de l'ecran (par-dessus les montagnes)
    $g.DrawPath($pen, $gp)

    # Pied : trait vertical (16,22)-(16,26) et barre (12,26)-(20,26) a l'echelle
    $g.DrawLine($pen, [float](16 * $s), [float](22 * $s), [float](16 * $s), [float](26 * $s))
    $g.DrawLine($pen, [float](12 * $s), [float](26 * $s), [float](20 * $s), [float](26 * $s))

    $g.Dispose()
    $pen.Dispose()
    $brush.Dispose()
    $brushMontagnes.Dispose()
    $gp.Dispose()
    $clipPath.Dispose()

    return $bmp
}

function New-TrayIcon {
    param(
        [System.Drawing.Color] $couleur,
        # Couleur des montagnes ; par defaut la meme que le reste (variante pause).
        [System.Drawing.Color] $couleurMontagnes = $couleur
    )

    $bmp = New-LogoBitmap -taille 32 -couleur $couleur -couleurMontagnes $couleurMontagnes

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

# Genere les octets RGBA bruts d'un bitmap de taille arbitraire (pour icon-64.rgba).
function Get-RgbaBytes {
    param(
        [System.Drawing.Bitmap] $bmp,
        [int] $taille
    )
    $byteCount = $taille * $taille * 4
    $rect = [System.Drawing.Rectangle]::new(0, 0, $taille, $taille)
    $data = $bmp.LockBits($rect, [System.Drawing.Imaging.ImageLockMode]::ReadOnly,
                           [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $bytes = [byte[]]::new($byteCount)
    [System.Runtime.InteropServices.Marshal]::Copy($data.Scan0, $bytes, 0, $byteCount)
    $bmp.UnlockBits($data)
    for ($i = 0; $i -lt $byteCount; $i += 4) {
        $b = $bytes[$i]
        $bytes[$i] = $bytes[$i + 2]
        $bytes[$i + 2] = $b
    }
    return $bytes
}

# Encode un Bitmap GDI+ en PNG en memoire et retourne les octets.
function Get-PngBytes {
    param([System.Drawing.Bitmap] $bmp)
    $ms = [System.IO.MemoryStream]::new()
    $bmp.Save($ms, [System.Drawing.Imaging.ImageFormat]::Png)
    return $ms.ToArray()
}

# Assemble un fichier ICO multi-tailles a partir de bitmaps PNG en memoire.
# Format ICO : ICONDIR (6 octets) + N x ICONDIRENTRY (16 octets) + donnees PNG.
# Largeur/hauteur = 0 pour les entrees de taille 256 (convention ICO).
function New-IcoFile {
    param(
        [int[]] $tailles,
        [System.Drawing.Color] $couleur,
        [System.Drawing.Color] $couleurMontagnes = $couleur
    )

    $n = $tailles.Count
    # Taille fixe du header : 6 + n*16
    $headerSize = 6 + $n * 16

    # Genere les donnees PNG pour chaque taille
    $pngBlocs = @()
    foreach ($t in $tailles) {
        $bmp = New-LogoBitmap -taille $t -couleur $couleur -couleurMontagnes $couleurMontagnes
        $pngBlocs += ,@{ taille = $t; donnees = (Get-PngBytes $bmp) }
        $bmp.Dispose()
    }

    # Calcule l'offset de debut de chaque image PNG (apres le header complet)
    $offsets = @()
    $offset = $headerSize
    foreach ($bloc in $pngBlocs) {
        $offsets += $offset
        $offset += $bloc.donnees.Length
    }

    # Construit le fichier ICO en memoire
    $ms = [System.IO.MemoryStream]::new()
    $bw = [System.IO.BinaryWriter]::new($ms)

    # ICONDIR : reserved=0, type=1 (ICO), count=n
    $bw.Write([uint16]0)       # reserved
    $bw.Write([uint16]1)       # type ICO
    $bw.Write([uint16]$n)      # nombre d'images

    # ICONDIRENTRY par image
    for ($i = 0; $i -lt $n; $i++) {
        $t = $pngBlocs[$i].taille
        # Largeur et hauteur : 0 signifie 256 selon la spec ICO
        $dim = if ($t -eq 256) { 0 } else { $t }
        $bw.Write([byte]$dim)       # largeur
        $bw.Write([byte]$dim)       # hauteur
        $bw.Write([byte]0)          # nombre de couleurs dans la palette (0 = aucune)
        $bw.Write([byte]0)          # reserved
        $bw.Write([uint16]1)        # plans couleur
        $bw.Write([uint16]32)       # bits par pixel
        $bw.Write([uint32]$pngBlocs[$i].donnees.Length)  # taille des donnees
        $bw.Write([uint32]$offsets[$i])                  # offset des donnees
    }

    # Donnees PNG (Write(byte[],offset,count) pour eviter la mauvaise surcharge)
    foreach ($bloc in $pngBlocs) {
        $bw.Write($bloc.donnees, 0, $bloc.donnees.Length)
    }

    $bw.Flush()
    $result = $ms.ToArray()
    $bw.Dispose()
    $ms.Dispose()
    return $result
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

# icon-64.rgba : meme dessin que tray-active, 64x64, RGBA brut (pour la fenetre eframe)
$bmp64 = New-LogoBitmap -taille 64 -couleur $colorActive -couleurMontagnes $colorMontagnes
$bytes64 = Get-RgbaBytes -bmp $bmp64 -taille 64
$bmp64.Dispose()
$pathIcon64 = Join-Path $assetsDir "icon-64.rgba"
[System.IO.File]::WriteAllBytes($pathIcon64, $bytes64)
Write-Host "Ecrit : $pathIcon64 ($($bytes64.Length) octets)"

# icon.ico : multi-tailles 16/32/48/64/256, entrees PNG, couleurs identiques au tray actif
$icoTailles = @(16, 32, 48, 64, 256)
$icoBytes = New-IcoFile -tailles $icoTailles -couleur $colorActive -couleurMontagnes $colorMontagnes
$pathIco = Join-Path $assetsDir "icon.ico"
[System.IO.File]::WriteAllBytes($pathIco, $icoBytes)
# Verification : les 4 premiers octets doivent etre 00 00 01 00 et le 5e = nombre d'images (05)
$magic = $icoBytes[0..5] | ForEach-Object { $_.ToString("X2") }
Write-Host "Ecrit : $pathIco ($($icoBytes.Length) octets) -- magic: $($magic -join ' ')"
