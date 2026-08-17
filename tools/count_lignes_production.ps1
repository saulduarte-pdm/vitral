<#
.SYNOPSIS
    Compte les lignes de code de PRODUCTION de chaque fichier Rust de src/,
    en excluant tout item marque `#[cfg(test)]`.

.DESCRIPTION
    Outil d'etat des lieux de la "dette figee" du chantier de remise en ordre
    (voir docs/PLAN.md, decision "Plafond de 800 lignes, dette figee") : le
    plafond de 800 lignes porte sur le code de production, a l'exclusion de ce
    qui est marque `#[cfg(test)]`.

    Un simple decoupage "tout ce qui suit le premier #[cfg(test)]" serait faux :
    plusieurs fichiers du depot (src/rotation.rs notamment) entrelacent du code
    de production et des blocs `#[cfg(test)] mod xyz { ... }` tout au long du
    fichier, pas seulement a la fin.

    Algorithme :
      - lecture ligne a ligne, en tenant une profondeur d'accolades globale ;
      - le contenu d'un commentaire `//` de fin de ligne est retire avant de
        compter les accolades de cette ligne, pour ne pas se faire piéger par
        un `{` ou un `}` en commentaire. La recherche du `//` ignore ce qui se
        trouve entre guillemets (etat "dans une chaine" bascule sur chaque `"`
        non echappe), et ignore aussi les `//` d'un commentaire de doc `///`
        deja traite comme commentaire ;
      - une ligne dont le contenu trime commence par `#[cfg(test)]` ouvre une
        zone exclue. La zone couvre cette ligne et toutes les suivantes tant
        que la profondeur d'accolades n'est pas redescendue au niveau qu'elle
        avait juste avant cette ligne. La ligne qui fait redescendre la
        profondeur a ce niveau est la DERNIERE ligne exclue ;
      - la profondeur est calculee sur TOUTES les lignes, exclues ou non, pour
        rester correcte ;
      - toutes les lignes non exclues comptent, y compris les lignes vides et
        les commentaires de production (le plafond du PRD parle de lignes, pas
        de lignes non vides).

.EXAMPLE
    pwsh -File tools/count_lignes_production.ps1

.NOTES
    Aucun argument, aucune dependance externe, aucune ecriture de fichier :
    le tableau part sur stdout, a l'appelant de rediriger s'il veut le garder.
#>

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

# Racine du depot : le dossier parent de tools/, quel que soit le repertoire
# courant de l'appelant.
$racine = Split-Path -Parent $PSScriptRoot
$src = Join-Path $racine 'src'

if (-not (Test-Path -LiteralPath $src)) {
    Write-Error "Dossier introuvable : $src"
    exit 1
}

<#
.SYNOPSIS
    Retire d'une ligne Rust le commentaire `//` de fin de ligne, en respectant
    les chaines entre guillemets.
#>
function Remove-CommentaireLigne {
    param([string]$Ligne)

    $dansChaine = $false
    $i = 0
    while ($i -lt $Ligne.Length) {
        $c = $Ligne[$i]
        if ($c -eq '\' -and $dansChaine) {
            # Echappement a l'interieur d'une chaine : le caractere suivant
            # ne peut pas fermer la chaine.
            $i += 2
            continue
        }
        if ($c -eq '"') {
            $dansChaine = -not $dansChaine
            $i++
            continue
        }
        if (-not $dansChaine -and $c -eq '/' -and ($i + 1) -lt $Ligne.Length -and $Ligne[$i + 1] -eq '/') {
            return $Ligne.Substring(0, $i)
        }
        $i++
    }
    return $Ligne
}

$fichiers = Get-ChildItem -LiteralPath $src -Recurse -Filter '*.rs' -File | Sort-Object FullName
$resultats = @()

foreach ($f in $fichiers) {
    $lignes = [System.IO.File]::ReadAllLines($f.FullName)

    $profondeur = 0
    # Niveau de profondeur auquel la zone exclue courante se referme.
    # $null = aucune zone exclue en cours.
    $niveauSortie = $null
    $total = 0
    $test = 0

    foreach ($ligne in $lignes) {
        $total++

        $trime = $ligne.Trim()
        $ouvreZone = ($niveauSortie -eq $null) -and $trime.StartsWith('#[cfg(test)]')
        if ($ouvreZone) {
            # La zone se refermera quand la profondeur redescendra au niveau
            # qu'elle a AVANT le traitement des accolades de cette ligne.
            $niveauSortie = $profondeur
        }

        $exclue = ($niveauSortie -ne $null)

        # Profondeur mise a jour sur TOUTES les lignes, exclues comprises.
        $code = Remove-CommentaireLigne -Ligne $ligne
        $ouvrantes = ([regex]::Matches($code, '\{')).Count
        $fermantes = ([regex]::Matches($code, '\}')).Count
        $profondeur += $ouvrantes - $fermantes

        if ($exclue) {
            $test++
            # La ligne qui ramene la profondeur au niveau de sortie est la
            # derniere ligne exclue : la zone se ferme apres l'avoir comptee.
            # Le cas `#[cfg(test)] fn foo() { ... }` sur une seule ligne se
            # referme donc bien immediatement.
            if ($profondeur -le $niveauSortie -and -not $ouvreZone) {
                $niveauSortie = $null
            }
            elseif ($ouvreZone -and $ouvrantes -gt 0 -and $profondeur -le $niveauSortie) {
                $niveauSortie = $null
            }
        }
    }

    $chemin = $f.FullName.Substring($racine.Length).TrimStart('\', '/')
    $resultats += [pscustomobject]@{
        Fichier          = $chemin -replace '\\', '/'
        LignesTotal      = $total
        LignesTest       = $test
        LignesProduction = $total - $test
    }
}

$resultats = $resultats | Sort-Object -Property LignesProduction -Descending

$largeurFichier = 8
foreach ($r in $resultats) {
    if ($r.Fichier.Length -gt $largeurFichier) { $largeurFichier = $r.Fichier.Length }
}

$entete = '{0}  {1,12}  {2,18}  {3,16}' -f 'Fichier'.PadRight($largeurFichier), 'LignesTotal', 'LignesTest(exclues)', 'LignesProduction'
Write-Output $entete
Write-Output ('-' * $entete.Length)

foreach ($r in $resultats) {
    Write-Output ('{0}  {1,12}  {2,18}  {3,16}' -f $r.Fichier.PadRight($largeurFichier), $r.LignesTotal, $r.LignesTest, $r.LignesProduction)
}

$sommeTotal = ($resultats | Measure-Object -Property LignesTotal -Sum).Sum
$sommeTest = ($resultats | Measure-Object -Property LignesTest -Sum).Sum
$sommeProd = ($resultats | Measure-Object -Property LignesProduction -Sum).Sum

Write-Output ('-' * $entete.Length)
Write-Output ('{0}  {1,12}  {2,18}  {3,16}' -f 'TOTAL'.PadRight($largeurFichier), $sommeTotal, $sommeTest, $sommeProd)
