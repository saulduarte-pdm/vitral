# Genere les icones de menu tray 16x16 RGBA brutes a partir de la fonte Lucide.
#
# Pour chaque entree du mapping ci-dessous, produit deux fichiers :
#   assets/menu/<nom>-light-16.rgba  teinte vive (pour menu sombre)
#   assets/menu/<nom>-dark-16.rgba   teinte soutenue (pour menu clair)
# Chaque icone porte une couleur semantique issue de la palette du restyle
# Windows 11 (accent bleu #2563EB, succes vert #16A34A, warning orange
# #EA580C, danger rouge #DC2626), eclaircie pour le menu sombre.
#
# Chaque fichier fait 1024 octets (16 * 16 * 4 canaux RGBA).
# LockBits GDI+ livre du BGRA ; on permute R et B avant l'ecriture.
# Script idempotent : peut etre relance sans effet de bord.
#
# Chemin de la fonte Lucide issue du cache cargo (a ajuster si la version change).
$lucideTtfPath = "$env:USERPROFILE\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\lucide-icons-1.24.0\lucide.ttf"

Add-Type -AssemblyName System.Drawing

$root = Split-Path $PSScriptRoot -Parent
$menuDir = Join-Path $root "assets\menu"
if (-not (Test-Path $menuDir)) {
    New-Item -ItemType Directory -Path $menuDir | Out-Null
}

# Charge la fonte Lucide via PrivateFontCollection
$pfc = [System.Drawing.Text.PrivateFontCollection]::new()
$pfc.AddFontFile($lucideTtfPath)
$fontFamily = $pfc.Families[0]

function RGB([int]$r, [int]$g, [int]$b) {
    return [System.Drawing.Color]::FromArgb(255, $r, $g, $b)
}

# Couleurs semantiques : Light = teinte vive pour menu sombre,
# Dark = teinte soutenue pour menu clair.
$bleuVif     = RGB 0x60 0xA5 0xFA;  $bleuFonce   = RGB 0x25 0x63 0xEB
$vertVif     = RGB 0x4A 0xDE 0x80;  $vertFonce   = RGB 0x16 0xA3 0x4A
$orangeVif   = RGB 0xFB 0x92 0x3C;  $orangeFonce = RGB 0xEA 0x58 0x0C
$rougeVif    = RGB 0xF8 0x71 0x71;  $rougeFonce  = RGB 0xDC 0x26 0x26
$grisClair   = RGB 0xE8 0xE8 0xE8;  $grisFonce   = RGB 0x40 0x40 0x40
$jauneVif    = RGB 0xFA 0xCC 0x15;  $jauneFonce  = RGB 0xCA 0x8A 0x04

# Mapping : nom du fichier => codepoint unicode Lucide + couleurs par theme
# Source des codepoints : lucide-icons-1.24.0/src/icon.rs, impl From<Icon> for char
$mapping = [ordered]@{
    # Play      => U+E13C, vert (action de demarrage)
    "demarrer" = @{ Glyph = [char]0xe13c; Light = $vertVif;   Dark = $vertFonce }
    # SkipForward => U+E160, bleu accent (navigation)
    "suivant"  = @{ Glyph = [char]0xe160; Light = $bleuVif;   Dark = $bleuFonce }
    # SkipBack  => U+E15F, bleu accent (navigation)
    "precedent" = @{ Glyph = [char]0xe15f; Light = $bleuVif;  Dark = $bleuFonce }
    # FastForward => U+E0BD, bleu accent (navigation)
    "seek"     = @{ Glyph = [char]0xe0bd; Light = $bleuVif;   Dark = $bleuFonce }
    # Pause     => U+E12E, orange (etat suspendu)
    "pause"    = @{ Glyph = [char]0xe12e; Light = $orangeVif; Dark = $orangeFonce }
    # Eye       => U+E0BA, bleu accent
    "revoir"   = @{ Glyph = [char]0xe0ba; Light = $bleuVif;   Dark = $bleuFonce }
    # MonitorOff => U+E1DC, gris neutre
    "ecran-noir" = @{ Glyph = [char]0xe1dc; Light = $grisClair; Dark = $grisFonce }
    # AppWindow => U+E426, bleu accent
    "fenetre"  = @{ Glyph = [char]0xe426; Light = $bleuVif;   Dark = $bleuFonce }
    # X         => U+E1B2, rouge (sortie)
    "quitter"  = @{ Glyph = [char]0xe1b2; Light = $rougeVif;  Dark = $rougeFonce }
    # Ban       => U+E051, rouge (action destructive : exclure durablement)
    "bannir"   = @{ Glyph = [char]0xe051; Light = $rougeVif;  Dark = $rougeFonce }
    # Undo2     => U+E2A1, vert (action correctrice : annuler l'exclusion)
    "debannir" = @{ Glyph = [char]0xe2a1; Light = $vertVif;   Dark = $vertFonce }
    # Star      => U+E176, jaune (marquer)
    "favori"   = @{ Glyph = [char]0xe176; Light = $jauneVif;  Dark = $jauneFonce }
    # StarOff   => U+E2B0, gris neutre
    "retirer-favori" = @{ Glyph = [char]0xe2b0; Light = $grisClair; Dark = $grisFonce }
}

function New-MenuIcon {
    param(
        [char] $glyph,
        [System.Drawing.Color] $couleur,
        [string] $nom
    )

    $size = 16
    $bmp = [System.Drawing.Bitmap]::new($size, $size, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
    $g.TextRenderingHint = [System.Drawing.Text.TextRenderingHint]::AntiAliasGridFit
    $g.Clear([System.Drawing.Color]::Transparent)

    # Taille de police ~12px ; le glyphe Lucide s'inscrit dans le carre
    $fontSize = 12.0
    $font = [System.Drawing.Font]::new($fontFamily, $fontSize, [System.Drawing.FontStyle]::Regular, [System.Drawing.GraphicsUnit]::Pixel)

    $brush = [System.Drawing.SolidBrush]::new($couleur)
    $str = [string]$glyph

    # Mesure pour centrer
    $sf = [System.Drawing.StringFormat]::GenericTypographic
    $sf.Alignment = [System.Drawing.StringAlignment]::Center
    $sf.LineAlignment = [System.Drawing.StringAlignment]::Center

    $rect = [System.Drawing.RectangleF]::new(0, 0, $size, $size)
    $g.DrawString($str, $font, $brush, $rect, $sf)

    $g.Dispose()
    $font.Dispose()
    $brush.Dispose()
    $sf.Dispose()

    # Extraire BGRA et permuter -> RGBA
    $byteCount = $size * $size * 4
    $rectLock = [System.Drawing.Rectangle]::new(0, 0, $size, $size)
    $data = $bmp.LockBits($rectLock, [System.Drawing.Imaging.ImageLockMode]::ReadOnly,
                           [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $bytes = [byte[]]::new($byteCount)
    [System.Runtime.InteropServices.Marshal]::Copy($data.Scan0, $bytes, 0, $byteCount)
    $bmp.UnlockBits($data)
    $bmp.Dispose()

    # Permutation B et R : indice 0=B 1=G 2=R 3=A -> sortie 0=R 1=G 2=B 3=A
    for ($i = 0; $i -lt $byteCount; $i += 4) {
        $b = $bytes[$i]
        $bytes[$i] = $bytes[$i + 2]
        $bytes[$i + 2] = $b
    }

    return $bytes
}

$total = 0
foreach ($entry in $mapping.GetEnumerator()) {
    $nom   = $entry.Key
    $spec  = $entry.Value

    $pathLight = Join-Path $menuDir "$nom-light-16.rgba"
    $pathDark  = Join-Path $menuDir "$nom-dark-16.rgba"

    $bytesLight = New-MenuIcon -glyph $spec.Glyph -couleur $spec.Light -nom $nom
    [System.IO.File]::WriteAllBytes($pathLight, $bytesLight)
    Write-Host "Ecrit : $pathLight ($($bytesLight.Length) octets)"

    $bytesDark = New-MenuIcon -glyph $spec.Glyph -couleur $spec.Dark -nom $nom
    [System.IO.File]::WriteAllBytes($pathDark, $bytesDark)
    Write-Host "Ecrit : $pathDark ($($bytesDark.Length) octets)"

    $total += 2
}

$pfc.Dispose()
Write-Host ""
Write-Host "Total : $total fichiers generes dans $menuDir"
