<#
.SYNOPSIS
    Exporte le code source d'un projet Rust en un seul fichier Markdown,
    pret a etre colle a une IA dans un navigateur pour comprendre le code
    et proposer des corrections.

.DESCRIPTION
    Script generique et reutilisable dans n'importe quelle appli Rust :
    aucun nom de fichier ni chemin specifique a un projet n'est code en dur.
    Le script lit le nom du projet dans Cargo.toml, parcourt Cargo.toml,
    build.rs (s'il existe) et tous les fichiers .rs sous src\, examples\,
    tests\ et benches\ (recursivement, quand ces dossiers existent), et
    produit un unique fichier Markdown contenant :
      - un titre (nom du projet + date de generation),
      - l'arborescence des fichiers inclus,
      - le contenu integral de Cargo.toml,
      - le contenu de build.rs (si present),
      - le contenu de chaque fichier .rs trouve.

    Les dossiers target\, .git\, node_modules\, le fichier Cargo.lock et
    tout fichier binaire sont systematiquement exclus, en plus des motifs
    fournis via -ExtraExclude.

.PARAMETER Root
    Racine du projet Rust a exporter. Par defaut, le dossier courant (".").

.PARAMETER Output
    Chemin du fichier Markdown a produire. Par defaut, "export_code.md"
    dans -Root.

.PARAMETER ExtraExclude
    Tableau de motifs supplementaires (wildcards PowerShell, ex: "*.generated.rs")
    a exclure de l'export, en plus des exclusions systematiques.

.EXAMPLE
    .\tools\export_code_md.ps1

    Exporte le projet courant dans .\export_code.md

.EXAMPLE
    .\tools\export_code_md.ps1 -Root "C:\projets\mon-appli" -Output "C:\temp\export.md"

    Exporte un autre projet vers un chemin de sortie choisi.

.EXAMPLE
    .\tools\export_code_md.ps1 -ExtraExclude @("*fixtures*", "*.snap")

    Exporte le projet courant en excluant en plus les fichiers de fixtures
    et les snapshots.
#>

param(
    [string] $Root = ".",
    [string] $Output = "",
    [string[]] $ExtraExclude = @()
)

$ErrorActionPreference = "Stop"

# --- Validation du depot -----------------------------------------------

$Root = (Resolve-Path -LiteralPath $Root -ErrorAction SilentlyContinue)?.Path
if (-not $Root) {
    Write-Error "Chemin -Root introuvable."
    exit 1
}

$cargoTomlPath = Join-Path $Root "Cargo.toml"
if (-not (Test-Path -LiteralPath $cargoTomlPath -PathType Leaf)) {
    Write-Error "Aucun Cargo.toml trouve dans '$Root'. Ce script s'attend a une racine de projet Rust valide."
    exit 1
}

if ([string]::IsNullOrWhiteSpace($Output)) {
    $Output = Join-Path $Root "export_code.md"
}

# --- Encodage UTF-8 sans BOM --------------------------------------------

$utf8NoBom = [System.Text.UTF8Encoding]::new($false)

function Read-TextFileUtf8 {
    param([string] $Path)
    $bytes = [System.IO.File]::ReadAllBytes($Path)
    # Retire un BOM UTF-8 eventuel avant decodage.
    if ($bytes.Length -ge 3 -and $bytes[0] -eq 0xEF -and $bytes[1] -eq 0xBB -and $bytes[2] -eq 0xBF) {
        $bytes = $bytes[3..($bytes.Length - 1)]
    }
    return [System.Text.Encoding]::UTF8.GetString($bytes)
}

# --- Nom du projet --------------------------------------------------------

$cargoTomlContent = Read-TextFileUtf8 -Path $cargoTomlPath
$projectName = $null
foreach ($line in ($cargoTomlContent -split "`r?`n")) {
    if ($line -match '^\s*name\s*=\s*"([^"]+)"\s*$') {
        $projectName = $Matches[1]
        break
    }
}
if (-not $projectName) {
    $projectName = Split-Path -Leaf $Root
}

# --- Detection de fichier binaire -----------------------------------------

function Test-BinaryFile {
    param([string] $Path)
    try {
        $fs = [System.IO.File]::OpenRead($Path)
        try {
            $len = [Math]::Min(8000, $fs.Length)
            if ($len -eq 0) { return $false }
            $buffer = New-Object byte[] $len
            [void]$fs.Read($buffer, 0, $len)
            foreach ($b in $buffer) {
                if ($b -eq 0) { return $true }
            }
            return $false
        }
        finally {
            $fs.Dispose()
        }
    }
    catch {
        # Si le fichier n'est pas lisible, on le traite comme binaire pour l'exclure.
        return $true
    }
}

# --- Exclusions systematiques ----------------------------------------------

$systemicDirExcludes = @("target", ".git", "node_modules")
$systemicFileExcludes = @("Cargo.lock")

function Test-ExcludedPath {
    param([string] $RelativePath)

    $normalized = $RelativePath -replace '\\', '/'
    $segments = $normalized -split '/'

    foreach ($dir in $systemicDirExcludes) {
        if ($segments -contains $dir) { return $true }
    }

    $leaf = $segments[$segments.Length - 1]
    foreach ($f in $systemicFileExcludes) {
        if ($leaf -eq $f) { return $true }
    }

    foreach ($pattern in $ExtraExclude) {
        if ($normalized -like $pattern -or $leaf -like $pattern) { return $true }
    }

    return $false
}

# --- Collecte des fichiers a inclure ---------------------------------------
# Ordre : Cargo.toml, build.rs (si present), puis les .rs sous
# src/, examples/, tests/, benches/ (recursif, dossiers optionnels).

$includedFiles = New-Object System.Collections.Generic.List[string]

$includedFiles.Add($cargoTomlPath)

$buildRsPath = Join-Path $Root "build.rs"
$hasBuildRs = Test-Path -LiteralPath $buildRsPath -PathType Leaf
if ($hasBuildRs -and -not (Test-ExcludedPath -RelativePath "build.rs")) {
    $includedFiles.Add($buildRsPath)
}

$rustDirs = @("src", "examples", "tests", "benches")
foreach ($dirName in $rustDirs) {
    $dirPath = Join-Path $Root $dirName
    if (-not (Test-Path -LiteralPath $dirPath -PathType Container)) { continue }

    $rsFiles = Get-ChildItem -LiteralPath $dirPath -Recurse -File -Filter "*.rs" |
        Sort-Object FullName

    foreach ($file in $rsFiles) {
        $relative = $file.FullName.Substring($Root.Length).TrimStart('\', '/')
        if (Test-ExcludedPath -RelativePath $relative) { continue }
        if (Test-BinaryFile -Path $file.FullName) { continue }
        $includedFiles.Add($file.FullName)
    }
}

# --- Construction de l'arborescence -----------------------------------------

function Get-RelativePath {
    param([string] $FullPath, [string] $BasePath)
    $rel = $FullPath.Substring($BasePath.Length).TrimStart('\', '/')
    return ($rel -replace '\\', '/')
}

$relativePaths = $includedFiles | ForEach-Object { Get-RelativePath -FullPath $_ -BasePath $Root } | Sort-Object

function New-TreeLines {
    param([string[]] $Paths)

    # Construit un arbre imbrique (hashtable ordonnee) a partir des chemins relatifs.
    $tree = [ordered]@{}
    foreach ($p in $Paths) {
        $parts = $p -split '/'
        $node = $tree
        for ($i = 0; $i -lt $parts.Length; $i++) {
            $part = $parts[$i]
            $isLeaf = ($i -eq $parts.Length - 1)
            if ($isLeaf) {
                if (-not $node.Contains($part)) { $node[$part] = $null }
            }
            else {
                if (-not $node.Contains($part) -or $null -eq $node[$part]) {
                    $node[$part] = [ordered]@{}
                }
                $node = $node[$part]
            }
        }
    }

    $lines = New-Object System.Collections.Generic.List[string]

    function Write-Node {
        param($Node, [string] $Prefix)

        $keys = @($Node.Keys)
        for ($i = 0; $i -lt $keys.Count; $i++) {
            $key = $keys[$i]
            $isLast = ($i -eq $keys.Count - 1)
            $connector = if ($isLast) { "+-- " } else { "|-- " }
            $lines.Add("$Prefix$connector$key")

            $child = $Node[$key]
            if ($child -is [System.Collections.Specialized.OrderedDictionary]) {
                $childPrefix = if ($isLast) { "$Prefix    " } else { "$Prefix|   " }
                Write-Node -Node $child -Prefix $childPrefix
            }
        }
    }

    Write-Node -Node $tree -Prefix ""
    return $lines
}

$treeLines = New-TreeLines -Paths $relativePaths

# --- Construction du document Markdown --------------------------------------

$fence = '````'
$dateIso = (Get-Date).ToString("yyyy-MM-dd")

$sb = New-Object System.Text.StringBuilder

[void]$sb.AppendLine("# $projectName - export du code source")
[void]$sb.AppendLine()
[void]$sb.AppendLine("Genere le $dateIso.")
[void]$sb.AppendLine()

[void]$sb.AppendLine("## Arborescence")
[void]$sb.AppendLine()
[void]$sb.AppendLine($fence)
[void]$sb.AppendLine("$projectName/")
foreach ($line in $treeLines) {
    [void]$sb.AppendLine($line)
}
[void]$sb.AppendLine($fence)
[void]$sb.AppendLine()

[void]$sb.AppendLine("## Cargo.toml")
[void]$sb.AppendLine()
[void]$sb.AppendLine("${fence}toml")
[void]$sb.AppendLine($cargoTomlContent.TrimEnd())
[void]$sb.AppendLine($fence)
[void]$sb.AppendLine()

if ($hasBuildRs -and $includedFiles.Contains($buildRsPath)) {
    $buildRsContent = Read-TextFileUtf8 -Path $buildRsPath
    [void]$sb.AppendLine("## build.rs")
    [void]$sb.AppendLine()
    [void]$sb.AppendLine("${fence}rust")
    [void]$sb.AppendLine($buildRsContent.TrimEnd())
    [void]$sb.AppendLine($fence)
    [void]$sb.AppendLine()
}

foreach ($fullPath in $includedFiles) {
    if ($fullPath -eq $cargoTomlPath -or $fullPath -eq $buildRsPath) { continue }

    $relative = Get-RelativePath -FullPath $fullPath -BasePath $Root
    $content = Read-TextFileUtf8 -Path $fullPath

    [void]$sb.AppendLine("## $relative")
    [void]$sb.AppendLine()
    [void]$sb.AppendLine("${fence}rust")
    [void]$sb.AppendLine($content.TrimEnd())
    [void]$sb.AppendLine($fence)
    [void]$sb.AppendLine()
}

# --- Ecriture du fichier -----------------------------------------------

$outputDir = Split-Path -Parent $Output
if ($outputDir -and -not (Test-Path -LiteralPath $outputDir)) {
    New-Item -ItemType Directory -Path $outputDir -Force | Out-Null
}

[System.IO.File]::WriteAllText($Output, $sb.ToString(), $utf8NoBom)

# --- Rapport final -------------------------------------------------------

$outputInfo = Get-Item -LiteralPath $Output
Write-Host ""
Write-Host "Fichier produit : $($outputInfo.FullName)"
Write-Host "Fichiers inclus : $($includedFiles.Count)"
Write-Host "Taille du .md   : $($outputInfo.Length) octets"
