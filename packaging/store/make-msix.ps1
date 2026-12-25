# Emballe vitral.exe, vitral.scr et mpv.exe dans un MSIX non signe.
# La signature Store est ajoutee par Partner Center au moment de la soumission.
#
# Exemple :
#   cargo build --release
#   .\packaging\store\make-msix.ps1 `
#     -Publisher 'CN=12345678-....' `
#     -PublisherDisplayName 'Prenom Nom' `
#     -MpvPath 'C:\chemin\mpv.exe'

param(
    [Parameter(Mandatory = $true)]
    [string] $Publisher,

    [Parameter(Mandatory = $true)]
    [string] $PublisherDisplayName,

    [string] $ExeDir = "target\release",
    [string] $MpvPath = "",
    [string] $OutDir = "target\store"
)

$ErrorActionPreference = "Stop"
$root = Resolve-Path (Join-Path $PSScriptRoot "..\..")
Set-Location $root

if ($Publisher -notlike "CN=*") {
    throw "Publisher doit commencer par CN= (valeur exacte du compte Partner Center)."
}

$versionLine = Select-String -Path "Cargo.toml" -Pattern '^\s*version\s*=\s*"(\d+\.\d+\.\d+)"' | Select-Object -First 1
if (-not $versionLine) {
    throw "Version introuvable dans Cargo.toml."
}
$packageVersion = "$($versionLine.Matches[0].Groups[1].Value).0"

$exe = Join-Path $ExeDir "vitral.exe"
$scr = Join-Path $ExeDir "vitral.scr"
if (-not (Test-Path $exe)) { throw "Manque $exe. Lancer cargo build --release." }
if (-not (Test-Path $scr)) { throw "Manque $scr. Le build release doit copier vitral.scr a cote de l'exe." }

if (-not $MpvPath) {
    $candidate = Join-Path $ExeDir "mpv.exe"
    if (Test-Path $candidate) { $MpvPath = $candidate }
}
if (-not $MpvPath -or -not (Test-Path $MpvPath)) {
    throw "mpv.exe introuvable. Passer -MpvPath, ou le deposer dans $ExeDir (comme la release GitHub)."
}

$makeappx = Get-ChildItem "C:\Program Files (x86)\Windows Kits\10\bin" -Recurse -Filter makeappx.exe -ErrorAction SilentlyContinue |
    Where-Object { $_.FullName -match '\\x64\\makeappx.exe$' } |
    Sort-Object FullName -Descending |
    Select-Object -First 1
if (-not $makeappx) {
    throw "makeappx.exe introuvable. Installer le Windows SDK."
}

$layout = Join-Path $OutDir "layout"
if (Test-Path $layout) { Remove-Item $layout -Recurse -Force }
New-Item -ItemType Directory -Force -Path (Join-Path $layout "Assets") | Out-Null

Copy-Item $exe (Join-Path $layout "vitral.exe")
Copy-Item $scr (Join-Path $layout "vitral.scr")
Copy-Item $MpvPath (Join-Path $layout "mpv.exe")
Copy-Item "LICENSE" (Join-Path $layout "LICENSE")
Copy-Item "packaging\store\PRIVACY.md" (Join-Path $layout "PRIVACY.md")
Copy-Item "packaging\store\THIRD-PARTY-NOTICES.txt" (Join-Path $layout "THIRD-PARTY-NOTICES.txt")
Copy-Item "packaging\store\RUST-LICENSES.txt" (Join-Path $layout "RUST-LICENSES.txt")
Copy-Item "packaging\store\licences\GPL-3.0.txt" (Join-Path $layout "GPL-3.0.txt")
Copy-Item "packaging\store\Assets\StoreLogo.png" (Join-Path $layout "Assets")
Copy-Item "packaging\store\Assets\Square44x44Logo.png" (Join-Path $layout "Assets")
Copy-Item "packaging\store\Assets\Square71x71Logo.png" (Join-Path $layout "Assets")
Copy-Item "packaging\store\Assets\Square150x150Logo.png" (Join-Path $layout "Assets")

$manifest = Get-Content "packaging\store\AppxManifest.xml" -Raw -Encoding UTF8
$manifest = $manifest.Replace("PUBLISHER_CN", $Publisher)
$manifest = $manifest.Replace("PUBLISHER_DISPLAY_NAME", $PublisherDisplayName)
$manifest = $manifest.Replace("PACKAGE_VERSION", $packageVersion)
$utf8NoBom = New-Object System.Text.UTF8Encoding $false
[System.IO.File]::WriteAllText((Join-Path $layout "AppxManifest.xml"), $manifest, $utf8NoBom)

New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
$msix = Join-Path $OutDir "Vitral-$packageVersion.msix"
if (Test-Path $msix) { Remove-Item $msix -Force }

& $makeappx.FullName pack /d $layout /p $msix /o
if ($LASTEXITCODE -ne 0) { throw "makeappx a echoue ($LASTEXITCODE)." }

Write-Output "Paquet non signe : $msix"
Write-Output "Version : $packageVersion"
Write-Output "Deposer ce fichier dans Partner Center. Ne pas le signer avec un certificat perso pour le Store."
