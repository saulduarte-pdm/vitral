# Genere les drapeaux FR et EN (Royaume-Uni) 24x16 RGBA bruts, embarques
# dans l'exe pour le selecteur de langue (point 4, i18n).
#
# Produit :
#   assets/stitch/flag-fr-24.rgba
#   assets/stitch/flag-en-24.rgba
# Chaque fichier fait 1536 octets (24 * 16 * 4 canaux RGBA).
# LockBits GDI+ livre du BGRA ; on permute R et B avant l'ecriture (meme
# pipeline que tools/gen_menu_icons.ps1).
# Script idempotent : peut etre relance sans effet de bord.

Add-Type -AssemblyName System.Drawing

$root = Split-Path $PSScriptRoot -Parent
$stitchDir = Join-Path $root "assets\stitch"
if (-not (Test-Path $stitchDir)) {
    New-Item -ItemType Directory -Path $stitchDir | Out-Null
}

$width = 24
$height = 16

function RGB([int]$r, [int]$g, [int]$b) {
    return [System.Drawing.Color]::FromArgb(255, $r, $g, $b)
}

$bleuFr  = RGB 0x00 0x55 0xA4
$blanc   = RGB 0xFF 0xFF 0xFF
$rougeFr = RGB 0xEF 0x41 0x35

$bleuEn  = RGB 0x01 0x21 0x69
$rougeEn = RGB 0xC8 0x10 0x2F

function Get-Bytes([System.Drawing.Bitmap] $bmp) {
    $byteCount = $width * $height * 4
    $rect = [System.Drawing.Rectangle]::new(0, 0, $width, $height)
    $data = $bmp.LockBits($rect, [System.Drawing.Imaging.ImageLockMode]::ReadOnly,
                           [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $bytes = [byte[]]::new($byteCount)
    [System.Runtime.InteropServices.Marshal]::Copy($data.Scan0, $bytes, 0, $byteCount)
    $bmp.UnlockBits($data)

    # Permutation B et R : indice 0=B 1=G 2=R 3=A -> sortie 0=R 1=G 2=B 3=A
    for ($i = 0; $i -lt $byteCount; $i += 4) {
        $b = $bytes[$i]
        $bytes[$i] = $bytes[$i + 2]
        $bytes[$i + 2] = $b
    }
    return $bytes
}

# --- Drapeau FR : trois bandes verticales egales bleu / blanc / rouge ---
function New-DrapeauFr {
    $bmp = [System.Drawing.Bitmap]::new($width, $height, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::None

    $bandeW = $width / 3.0
    $g.FillRectangle([System.Drawing.SolidBrush]::new($bleuFr), 0, 0, $bandeW, $height)
    $g.FillRectangle([System.Drawing.SolidBrush]::new($blanc), $bandeW, 0, $bandeW, $height)
    $g.FillRectangle([System.Drawing.SolidBrush]::new($rougeFr), 2 * $bandeW, 0, $width - 2 * $bandeW, $height)

    $g.Dispose()
    $bytes = Get-Bytes $bmp
    $bmp.Dispose()
    return $bytes
}

# --- Drapeau EN (Royaume-Uni) : Union Jack simplifie ---
function New-DrapeauEn {
    $bmp = [System.Drawing.Bitmap]::new($width, $height, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias

    # Fond bleu marine.
    $g.FillRectangle([System.Drawing.SolidBrush]::new($bleuEn), 0, 0, $width, $height)

    # Diagonales blanches (coin a coin), epaisseur ~4 px.
    $penDiagBlanche = [System.Drawing.Pen]::new($blanc, 4)
    $g.DrawLine($penDiagBlanche, 0, 0, $width - 1, $height - 1)
    $g.DrawLine($penDiagBlanche, $width - 1, 0, 0, $height - 1)

    # Croix blanche (verticale + horizontale centrale), epaisseur ~6 px.
    $penCroixBlanche = [System.Drawing.Pen]::new($blanc, 6)
    $cx = $width / 2.0
    $cy = $height / 2.0
    $g.DrawLine($penCroixBlanche, $cx, 0, $cx, $height)
    $g.DrawLine($penCroixBlanche, 0, $cy, $width, $cy)

    # Croix rouge par-dessus, epaisseur ~3 px.
    $penCroixRouge = [System.Drawing.Pen]::new($rougeEn, 3)
    $g.DrawLine($penCroixRouge, $cx, 0, $cx, $height)
    $g.DrawLine($penCroixRouge, 0, $cy, $width, $cy)

    # Diagonales rouges fines par-dessus les blanches, epaisseur ~2 px.
    $penDiagRouge = [System.Drawing.Pen]::new($rougeEn, 2)
    $g.DrawLine($penDiagRouge, 0, 0, $width - 1, $height - 1)
    $g.DrawLine($penDiagRouge, $width - 1, 0, 0, $height - 1)

    $g.Dispose()
    $bytes = Get-Bytes $bmp
    $bmp.Dispose()
    return $bytes
}

$fr = New-DrapeauFr
$frPath = Join-Path $stitchDir "flag-fr-24.rgba"
[System.IO.File]::WriteAllBytes($frPath, $fr)
Write-Host "Ecrit : $frPath ($($fr.Length) octets)"

$en = New-DrapeauEn
$enPath = Join-Path $stitchDir "flag-en-24.rgba"
[System.IO.File]::WriteAllBytes($enPath, $en)
Write-Host "Ecrit : $enPath ($($en.Length) octets)"
