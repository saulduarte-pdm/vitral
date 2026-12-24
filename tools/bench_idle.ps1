<#
.SYNOPSIS
    Mesure le cout idle d'un scenario du chantier P2-4 (benchmark du mode
    "fenetre cachee" de vitral) et l'enregistre dans un fichier JSON rejouable.

.DESCRIPTION
    Automatise les metriques M1 a M5 de la specification
    docs/archive/specs/2026-07-22-p2-4-benchmark-idle.md :
      - M1 : duree des routines DPC/ISR, imputee par pilote (via `xperf`,
             Windows Performance Toolkit, necessite des droits administrateur) ;
      - M2 : resolution du timer plateforme et processus demandeurs
             (via `powercfg /energy`, necessite des droits administrateur) ;
      - M3 : delta de TotalProcessorTime (temps CPU cumule) sur la duree
             de mesure, en millisecondes et en pourcentage d'un coeur ;
      - M4 : delta de changements de contexte du processus (somme, sur tous
             ses threads, du compteur brut ContextSwitchesPersec) ;
      - M5 : nombre de threads et de handles au debut et a la fin.

    M1 encadre l'integralite du scenario : la capture xperf demarre juste
    avant le debut de la mesure et s'arrete juste apres la fin, avec les
    providers `PROC_THREAD+LOADER+DPC+INTERRUPT` (voir la specification,
    section "Pourquoi xperf et non LatencyMon", pour la justification de ce
    choix de providers). La trace brute (.etl) et le rapport post-traite par
    l'action `dpcisr` sont ecrits sous -OutDir\etl\.

    IMPORTANT : la session de trace noyau ETW (NT Kernel Logger) est UNIQUE
    sur la machine. Si `xperf -on` echoue parce qu'une autre capture est deja
    en cours, ce script NE L'ARRETE PAS de sa propre initiative (ce serait
    detruire les donnees d'une capture en cours) : il s'arrete immediatement
    avec un message clair, sans rien ecrire, et c'est a l'operateur de
    decider s'il arrete l'autre capture avant de relancer ce script.

    Le script NE LANCE JAMAIS, NE FERME JAMAIS ET NE TUE JAMAIS le processus
    mesure. L'operateur pilote entierement le cycle de vie de l'application ;
    ce script se contente de s'y attacher en lecture seule (Get-Process,
    Get-CimInstance, powercfg et xperf en lecture/mesure). C'est un choix
    delibere, pas un oubli : mesurer un processus qu'on vient de perturber en
    le lancant fausserait le scenario.

    Pour le scenario S0 (aucun processus attendu), les metriques process
    (M3, M4, M5) sont enregistrees a null et le script ne cherche aucun
    processus -ProcessName : c'est le bruit de fond de la machine. M1 reste
    mesuree normalement pour S0 (c'est la reference de latence DPC/ISR de la
    machine, sans vitral).

    Pour S1 a S4, le script exige exactement un processus -ProcessName en
    cours d'execution :
      - zero processus trouve  -> arret avec message clair, rien n'est ecrit ;
      - plusieurs processus     -> arret avec message clair, rien n'est ecrit
                                    (mesurer le mauvais processus est pire
                                    que ne pas mesurer).

    M1 (xperf) et M2 (powercfg /energy) exigent tous deux des droits
    administrateur. Si le script n'est pas eleve, ou si xperf est introuvable
    (PATH, puis emplacement standard
    `C:\Program Files (x86)\Windows Kits\10\Windows Performance Toolkit\xperf.exe`),
    M1 est marquee NON_MESURE (motif explicite) et les autres mesures
    continuent normalement. Meme chose pour M2.

    Le rapport texte produit par l'action dpcisr est en outre post-traite en
    indicateurs chiffres, sous m1_latence_dpc_isr.indicateurs, separement
    pour le bloc DPC et le bloc Interrupt (chacun a $null si son bloc est
    absent du rapport, ou si aucune ligne d'intervalle n'y est reconnue ;
    dans ce cas indicateurs.raison explique pourquoi, sans jamais faire
    echouer le script) :
      - mediane_us_par_seconde et max_us_par_seconde : mediane et maximum,
        sur tous les intervalles d'une seconde de la trace, de la somme des
        microsecondes de temps DPC/ISR sur tous les coeurs (la mediane suit
        la convention "haute" : pour un nombre d'intervalles pair, c'est le
        plus grand des deux elements centraux, pas leur moyenne) ;
      - seconde_du_max : l'instant (secondes depuis le debut de la trace) ou
        ce maximum survient ;
      - pire_coeur_us_dans_le_max : la plus grande valeur d'un coeur unique
        dans cet intervalle-la (utile pour distinguer un pic reparti d'un
        pic concentre sur un seul coeur) ;
      - nb_intervalles : nombre d'intervalles d'une seconde analyses ;
      - top_modules : les 5 pilotes/modules au plus fort cumul sur toute la
        trace (nom et total en microsecondes, somme sur tous les coeurs).
    Ces indicateurs sont des grandeurs **comparatives entre scenarios**, pas
    des seuils absolus : S0 sert de reference machine (voir la
    specification, criteres C1/C2) ; c'est l'ecart entre S0 et un autre
    scenario (S2 en particulier) qui est significatif, pas leur valeur brute.

    Script idempotent : chaque execution produit un nouveau fichier
    horodate sous -OutDir (cree si absent, de meme que -OutDir\etl\) et ne
    modifie jamais rien d'autre sur le systeme (aucune cle de registre,
    aucun reglage, aucun acces reseau). Rejouer un scenario ne fait
    qu'ajouter de nouveaux fichiers de resultats.

    Verifie sous Windows PowerShell 5.1 (5.1.26100.8894) le 2026-07-22 et
    sous PowerShell 7 (pwsh). Session elevee obligatoire : xperf (M1) et
    powercfg /energy (M2) l'exigent tous deux.

.PARAMETER Scenario
    Scenario mesure, parmi S0 (rien de lance), S1 (fenetre visible, rotation
    arretee), S2 (mode --tray, rotation arretee, le cas de l'audit),
    S3 (--tray, rotation active, intervalle long) ou S4 (--tray, video active).

.PARAMETER DurationMinutes
    Duree de la mesure en minutes. Par defaut 10 (la specification recommande
    un minimum de 10 minutes pour distinguer le signal du bruit de la
    granularite du compteur de temps CPU, environ 15,6 ms).

.PARAMETER ProcessName
    Nom du processus a mesurer (sans l'extension .exe), tel qu'attendu par
    Get-Process. Par defaut "vitral". Ignore pour le scenario S0.

.PARAMETER OutDir
    Dossier de sortie des fichiers de resultats. Cree automatiquement s'il
    n'existe pas. Par defaut "bench/". Le sous-dossier "etl\" y est cree pour
    accueillir les traces xperf (.etl) et les rapports dpcisr (M1).

.EXAMPLE
    .\tools\bench_idle.ps1 -Scenario S0 -DurationMinutes 1

    Mesure de reference machine, une minute, aucun processus attendu.

.EXAMPLE
    .\tools\bench_idle.ps1 -Scenario S2 -DurationMinutes 10

    Mesure du cas de l'audit (mode --tray, rotation arretee) sur 10 minutes.
    L'operateur doit avoir prealablement lance `vitral.exe --tray`. Session
    PowerShell elevee recommandee pour que M1 (xperf) et M2 (powercfg) soient
    mesurees et non marquees NON_MESURE.

.EXAMPLE
    .\tools\bench_idle.ps1 -Scenario S1 -DurationMinutes 10 -ProcessName vitral -OutDir C:\temp\bench

    Mesure avec un dossier de sortie explicite.
#>

[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [ValidateSet("S0", "S1", "S2", "S3", "S4")]
    [string] $Scenario,

    [int] $DurationMinutes = 10,

    [string] $ProcessName = "vitral",

    [string] $OutDir = "bench/"
)

$ErrorActionPreference = "Stop"

# --- Resolution et validation du processus mesure --------------------------

$processusAttendu = $Scenario -ne "S0"
$processeCible = $null

if ($processusAttendu) {
    $candidats = @(Get-Process -Name $ProcessName -ErrorAction SilentlyContinue)

    if ($candidats.Count -eq 0) {
        Write-Error "Aucun processus '$ProcessName' trouve. Pour le scenario $Scenario, l'operateur doit d'abord lancer l'application dans l'etat cible. Rien n'a ete ecrit."
        exit 1
    }
    if ($candidats.Count -gt 1) {
        $idsListe = ($candidats | ForEach-Object { $_.Id }) -join ", "
        Write-Error "Plusieurs processus '$ProcessName' trouves (PID : $idsListe). Impossible de determiner lequel mesurer. Fermer les processus en trop et relancer. Rien n'a ete ecrit."
        exit 1
    }

    $processeCible = $candidats[0]
    Write-Host "Processus cible : $ProcessName (PID $($processeCible.Id))"
}
else {
    Write-Host "Scenario S0 : aucun processus attendu, mesure de la machine seule."
}

# --- Dossier de sortie -------------------------------------------------------

if (-not (Test-Path -LiteralPath $OutDir)) {
    New-Item -ItemType Directory -Path $OutDir -Force | Out-Null
}
$outDirResolved = (Resolve-Path -LiteralPath $OutDir).Path

$etlDir = Join-Path $outDirResolved "etl"
if (-not (Test-Path -LiteralPath $etlDir)) {
    New-Item -ItemType Directory -Path $etlDir -Force | Out-Null
}

# --- Contexte machine ---------------------------------------------------------

Add-Type -AssemblyName System.Windows.Forms
$nombreEcrans = [System.Windows.Forms.Screen]::AllScreens.Count

$osInfo = Get-CimInstance -ClassName Win32_OperatingSystem
$estAdmin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltinRole]::Administrator)

$versionBinaire = $null
$cheminBinaire = $null
if ($processeCible) {
    try {
        $cheminBinaire = $processeCible.Path
        if ($cheminBinaire) {
            $versionBinaire = [System.Diagnostics.FileVersionInfo]::GetVersionInfo($cheminBinaire).FileVersion
        }
    }
    catch {
        # Chemin ou version inaccessibles (droits insuffisants) : laisse a null.
    }
}

$contexteMachine = [ordered]@{
    windows_caption      = $osInfo.Caption
    windows_version      = $osInfo.Version
    nombre_ecrans        = $nombreEcrans
    version_binaire_mesuree = $versionBinaire
    chemin_binaire_mesure   = $cheminBinaire
    powershell_version   = $PSVersionTable.PSVersion.ToString()
    session_elevee       = $estAdmin
}

# --- Fonctions de mesure ------------------------------------------------------

# Somme, sur tous les threads d'un processus, du compteur brut de changements
# de contexte. Le compteur "ContextSwitchesPersec" est un compteur brut
# cumulatif malgre son nom (type PERF_COUNTER_COUNTER) : sa valeur seule n'est
# pas un taux, mais un delta entre deux releves donne bien un nombre de
# changements de contexte sur l'intervalle, ce qui est exactement M4.
function Get-ContextSwitchesTotal {
    param([int] $ProcessId)
    $threads = Get-CimInstance -ClassName Win32_PerfRawData_PerfProc_Thread -ErrorAction SilentlyContinue |
        Where-Object { $_.IDProcess -eq $ProcessId }
    if (-not $threads) { return 0 }
    $total = ($threads | Measure-Object -Property ContextSwitchesPersec -Sum).Sum
    if ($null -eq $total) { return 0 }
    return [int64]$total
}

# Releve instantane des compteurs M3/M4/M5 pour le processus cible.
function Get-ProcessSnapshot {
    param([System.Diagnostics.Process] $Process)
    $frais = Get-Process -Id $Process.Id -ErrorAction Stop
    [ordered]@{
        horodatage             = (Get-Date).ToString("o")
        temps_cpu_cumule_ms    = $frais.TotalProcessorTime.TotalMilliseconds
        nombre_threads         = $frais.Threads.Count
        nombre_handles         = $frais.HandleCount
        changements_contexte   = Get-ContextSwitchesTotal -ProcessId $frais.Id
    }
}

# --- M2 : resolution du timer plateforme (necessite l'elevation) -------------

function Measure-TimerResolution {
    param(
        [bool] $EstAdmin,
        [int] $DureeCaptureSecondes,
        [string] $NomProcessCible
    )

    $resultat = [ordered]@{
        statut                    = "NON_MESURE"
        raison                    = $null
        fichier_rapport           = $null
        duree_capture_secondes    = $DureeCaptureSecondes
        processus_detectes        = @()
        processus_cible_detecte   = $false
    }

    if (-not $EstAdmin) {
        $resultat.raison = "Script non execute en tant qu'administrateur : powercfg /energy exige l'elevation. Les autres mesures se poursuivent."
        Write-Host "M2 : NON_MESURE ($($resultat.raison))" -ForegroundColor Yellow
        return $resultat
    }

    $rapportPath = Join-Path ([System.IO.Path]::GetTempPath()) "vitral-bench-powercfg-$($Scenario)-$([guid]::NewGuid().ToString('N')).html"
    Write-Host "M2 : capture powercfg /energy en cours ($DureeCaptureSecondes s)..."

    try {
        & powercfg /energy /output $rapportPath /duration $DureeCaptureSecondes 2>&1 | Out-Null
    }
    catch {
        $resultat.statut = "NON_MESURE"
        $resultat.raison = "Echec de l'appel a powercfg : $($_.Exception.Message)"
        Write-Host "M2 : NON_MESURE ($($resultat.raison))" -ForegroundColor Yellow
        return $resultat
    }

    if (-not (Test-Path -LiteralPath $rapportPath)) {
        $resultat.raison = "powercfg n'a produit aucun rapport (fichier absent)."
        Write-Host "M2 : NON_MESURE ($($resultat.raison))" -ForegroundColor Yellow
        return $resultat
    }

    # Lecture en texte brut : recherche, autour des mentions de resolution du
    # timer plateforme (bilingue, le rapport suit la langue de l'OS), des noms
    # de processus demandeurs. Approche volontairement tolerante au format
    # exact du rapport (HTML), qui n'est pas un schema stable documente.
    $contenuRapport = Get-Content -LiteralPath $rapportPath -Raw -ErrorAction SilentlyContinue
    $resultat.fichier_rapport = $rapportPath

    if (-not $contenuRapport) {
        $resultat.raison = "Rapport powercfg vide ou illisible."
        Write-Host "M2 : NON_MESURE ($($resultat.raison))" -ForegroundColor Yellow
        return $resultat
    }

    $motsClesTimer = @("Platform Timer Resolution", "resolution de la minuterie", "résolution de la minuterie")
    $blocsTimer = @()
    foreach ($motCle in $motsClesTimer) {
        $motifs = [regex]::Matches($contenuRapport, [regex]::Escape($motCle), "IgnoreCase")
        foreach ($m in $motifs) {
            $debut = [Math]::Max(0, $m.Index - 200)
            $longueur = [Math]::Min(600, $contenuRapport.Length - $debut)
            $blocsTimer += $contenuRapport.Substring($debut, $longueur)
        }
    }

    $processusDetectes = New-Object System.Collections.Generic.HashSet[string]
    foreach ($bloc in $blocsTimer) {
        $exeMatches = [regex]::Matches($bloc, '([A-Za-z0-9_\-\.]+\.exe)', "IgnoreCase")
        foreach ($e in $exeMatches) {
            [void]$processusDetectes.Add($e.Value)
        }
    }

    $resultat.statut = "MESURE"
    $resultat.processus_detectes = @($processusDetectes)
    $cibleExe = "$NomProcessCible.exe"
    $resultat.processus_cible_detecte = [bool]($processusDetectes | Where-Object { $_ -ieq $cibleExe })

    Write-Host "M2 : MESURE (rapport : $rapportPath)"
    return $resultat
}

# --- M1 : latence DPC/ISR (necessite l'elevation) ----------------------------

# Localise xperf.exe : d'abord dans le PATH, puis a l'emplacement standard
# du Windows Performance Toolkit. Renvoie $null si introuvable.
function Get-XperfExecutable {
    $commande = Get-Command "xperf.exe" -ErrorAction SilentlyContinue
    if ($commande) { return $commande.Source }

    $cheminStandard = "C:\Program Files (x86)\Windows Kits\10\Windows Performance Toolkit\xperf.exe"
    if (Test-Path -LiteralPath $cheminStandard -PathType Leaf) { return $cheminStandard }

    return $null
}

# Demarre la session de trace ETW. N'est appelee que si xperf est localise et
# la session elevee (verifie par l'appelant). Providers fixes, imposes par la
# specification : PROC_THREAD+LOADER+DPC+INTERRUPT.
function Start-CaptureXperf {
    param([string] $XperfPath)
    $sortieBrute = & $XperfPath -on PROC_THREAD+LOADER+DPC+INTERRUPT 2>&1
    $codeSortie = $LASTEXITCODE
    return [ordered]@{
        demarree = ($codeSortie -eq 0)
        sortie   = ($sortieBrute | Out-String).Trim()
    }
}

# Arrete la session de trace demarree par CE script (jamais une session
# demarree par ailleurs, voir Start-CaptureXperf/garde-fou dans le corps
# principal) et fusionne la trace dans $EtlPath.
#
# Syntaxe : "-d <fichier>" suffit et arrete implicitement le NT Kernel Logger.
# Verifie dans "xperf -help stop" le 2026-07-22 : « Merge the ETL files of
# stopped logging sessions into merged.etl ; if no session is stopped
# explicitly, the "NT Kernel Logger" is stopped implicitly. » Un "-stop" nu
# place devant serait au mieux redondant : "-stop" attend une liste de loggers
# ou un couple profil/session, pas un appel sans argument.
function Stop-CaptureXperf {
    param([string] $XperfPath, [string] $EtlPath)
    $sortieBrute = & $XperfPath -d $EtlPath 2>&1
    $codeSortie = $LASTEXITCODE
    return [ordered]@{
        arretee = (($codeSortie -eq 0) -and (Test-Path -LiteralPath $EtlPath))
        sortie  = ($sortieBrute | Out-String).Trim()
    }
}

# Post-traite la trace .etl avec l'action dpcisr (statistiques DPC/ISR par
# pilote), vers un rapport texte exploitable sans Windows Performance Analyzer.
function Invoke-DpcIsrReport {
    param([string] $XperfPath, [string] $EtlPath, [string] $RapportPath)
    $sortieBrute = & $XperfPath -i $EtlPath -o $RapportPath -a dpcisr 2>&1
    $codeSortie = $LASTEXITCODE
    return [ordered]@{
        reussi = (($codeSortie -eq 0) -and (Test-Path -LiteralPath $RapportPath))
        sortie = ($sortieBrute | Out-String).Trim()
    }
}

# --- M1 : extraction d'indicateurs chiffres depuis le rapport dpcisr --------
# Rend les scenarios comparables sans relecture manuelle du rapport texte.
# Culture invariante forcee partout (voir remarque plus bas) : le rapport
# xperf est toujours en anglais (separateur decimal = point), alors que
# cette machine est en francais (separateur decimal = virgule). Un
# [double]$s ou [double]::Parse($s) nu, sensible a la culture courante,
# produirait un resultat faux (troncature sur la virgule) ou une exception.
$script:CultureInvariante = [System.Globalization.CultureInfo]::InvariantCulture

# Cherche l'index (0-based) de la premiere ligne dont le texte, une fois
# les espaces de bord retires, vaut exactement $Marqueur. -1 si absent.
function Get-IndexLigneExacte {
    param([string[]] $Lignes, [string] $Marqueur)
    for ($i = 0; $i -lt $Lignes.Count; $i++) {
        if ($Lignes[$i].Trim() -eq $Marqueur) { return $i }
    }
    return -1
}

# Extrait, dans un bloc (DPC ou Interrupt) du rapport dpcisr, les 5 modules
# de plus fort cumul sur toute la trace (somme des usec sur tous les coeurs).
# La table de modules est delimitee par le titre
# "CPU Usage Summing By Module For the Whole Trace", sa ligne d'en-tete
# (qui se termine par ", Module"), puis les lignes de donnees jusqu'a la
# premiere ligne vide. Chaque ligne de donnees se termine par le nom du
# module apres la derniere virgule, precedee d'autant de couples usec/% que
# de coeurs.
function Get-TopModulesDepuisBloc {
    param([string[]] $BlocLignes, [int] $Top = 5)

    $idxTitre = -1
    for ($i = 0; $i -lt $BlocLignes.Count; $i++) {
        if ($BlocLignes[$i] -match 'CPU Usage Summing By Module For the Whole Trace') { $idxTitre = $i; break }
    }
    if ($idxTitre -lt 0) { return $null }

    $idxEntete = -1
    for ($i = $idxTitre; $i -lt $BlocLignes.Count; $i++) {
        if ($BlocLignes[$i].TrimEnd() -match ',\s*Module$') { $idxEntete = $i; break }
    }
    if ($idxEntete -lt 0) { return $null }

    $totauxParModule = [ordered]@{}
    for ($i = $idxEntete + 1; $i -lt $BlocLignes.Count; $i++) {
        $ligne = $BlocLignes[$i]
        if ($ligne.Trim() -eq "") { break }

        $champs = $ligne -split ','
        if ($champs.Count -lt 2) { continue }
        $nomModule = $champs[-1].Trim()

        $sommeLigne = 0L
        for ($c = 0; $c -lt $champs.Count - 1; $c++) {
            $m = [regex]::Match($champs[$c], '(\d+)\s+[\d.]+')
            if ($m.Success) {
                $sommeLigne += [int64]::Parse($m.Groups[1].Value, $script:CultureInvariante)
            }
        }

        if ($totauxParModule.Contains($nomModule)) {
            $totauxParModule[$nomModule] += $sommeLigne
        }
        else {
            $totauxParModule[$nomModule] = $sommeLigne
        }
    }

    if ($totauxParModule.Count -eq 0) { return $null }

    $tries = $totauxParModule.GetEnumerator() | Sort-Object -Property Value -Descending | Select-Object -First $Top
    return @($tries | ForEach-Object { [ordered]@{ nom = $_.Key; total_us = $_.Value } })
}

# Calcule, sur un bloc (DPC ou Interrupt), les indicateurs par intervalle
# d'une seconde : mediane et maximum de la somme des usec tous coeurs
# confondus, l'instant du maximum, et le pire coeur unique dans cet
# intervalle-la. Chaque ligne de donnees a la forme
# "         0-1000      :,     13380   1.34,       125   0.01, ..." ; le
# scan porte sur tout le bloc (pas seulement sous l'en-tete "Usage From 0
# ms"), le motif "N-N      :," etant deja assez distinctif pour ne pas
# se confondre avec les lignes de la table de modules ou des histogrammes
# de temps ecoule, qui n'ont pas ce prefixe.
#
# Convention de mediane verifiee contre les valeurs de reference du
# chantier : mediane "haute", index floor(n/2) en base 0 (pour n pair,
# c'est le plus grand des deux elements centraux, pas leur moyenne).
function Get-StatsIntervallesDepuisBloc {
    param([string[]] $BlocLignes)

    $sommesParSeconde = New-Object System.Collections.Generic.List[double]
    $piresCoeurs = New-Object System.Collections.Generic.List[double]
    $secondes = New-Object System.Collections.Generic.List[double]

    foreach ($ligne in $BlocLignes) {
        $m = [regex]::Match($ligne, '^\s*(\d+)-(\d+)\s*:,(.*)$')
        if (-not $m.Success) { continue }

        $debutMs = [double]::Parse($m.Groups[1].Value, $script:CultureInvariante)
        $reste = $m.Groups[3].Value
        $valeurs = @([regex]::Matches($reste, '(\d+)\s+[\d.]+') | ForEach-Object { [double]::Parse($_.Groups[1].Value, $script:CultureInvariante) })
        if ($valeurs.Count -eq 0) { continue }

        $somme = ($valeurs | Measure-Object -Sum).Sum
        $pireCoeur = ($valeurs | Measure-Object -Maximum).Maximum

        $sommesParSeconde.Add($somme)
        $piresCoeurs.Add($pireCoeur)
        $secondes.Add([Math]::Floor($debutMs / 1000.0))
    }

    if ($sommesParSeconde.Count -eq 0) { return $null }

    $indexMax = 0
    for ($i = 1; $i -lt $sommesParSeconde.Count; $i++) {
        if ($sommesParSeconde[$i] -gt $sommesParSeconde[$indexMax]) { $indexMax = $i }
    }

    $triees = @($sommesParSeconde | Sort-Object)
    $n = $triees.Count
    $mediane = $triees[[int][Math]::Floor($n / 2.0)]

    return [ordered]@{
        mediane_us_par_seconde     = $mediane
        max_us_par_seconde         = $sommesParSeconde[$indexMax]
        seconde_du_max             = $secondes[$indexMax]
        pire_coeur_us_dans_le_max  = $piresCoeurs[$indexMax]
        nb_intervalles             = $n
        top_modules                = $null
    }
}

# Point d'entree du post-traitement chiffre : lit le rapport dpcisr, isole
# les blocs "DPC Info" et "Interrupt Info", et renvoie les indicateurs des
# deux (chacun a $null si son bloc est absent ou vide). Ne leve jamais
# d'exception : rapport absent, vide, tronque, ou sans aucune ligne
# d'intervalle reconnue se traduisent tous par un retour avec "raison"
# renseignee et les deux blocs a $null.
function Get-IndicateursDpcIsr {
    param([string] $RapportPath)

    $resultat = [ordered]@{
        raison = $null
        dpc    = $null
        interrupt = $null
    }

    if (-not $RapportPath -or -not (Test-Path -LiteralPath $RapportPath -PathType Leaf)) {
        $resultat.raison = "Rapport dpcisr introuvable : $RapportPath"
        return $resultat
    }

    try {
        $lignes = @(Get-Content -LiteralPath $RapportPath -ErrorAction Stop)
    }
    catch {
        $resultat.raison = "Lecture du rapport dpcisr impossible : $($_.Exception.Message)"
        return $resultat
    }

    if ($lignes.Count -eq 0) {
        $resultat.raison = "Rapport dpcisr vide."
        return $resultat
    }

    try {
        $idxDpc = Get-IndexLigneExacte -Lignes $lignes -Marqueur "DPC Info"
        $idxInterrupt = Get-IndexLigneExacte -Lignes $lignes -Marqueur "Interrupt Info"

        $blocDpc = $null
        $blocInterrupt = $null

        if ($idxDpc -ge 0) {
            $finDpc = if ($idxInterrupt -gt $idxDpc) { $idxInterrupt - 1 } else { $lignes.Count - 1 }
            if ($finDpc -ge $idxDpc) { $blocDpc = $lignes[$idxDpc..$finDpc] }
        }
        if ($idxInterrupt -ge 0) {
            $blocInterrupt = $lignes[$idxInterrupt..($lignes.Count - 1)]
        }

        if (-not $blocDpc -and -not $blocInterrupt) {
            $resultat.raison = "Ni 'DPC Info' ni 'Interrupt Info' trouves dans le rapport : format inattendu ou rapport tronque."
            return $resultat
        }

        if ($blocDpc) {
            $statsDpc = Get-StatsIntervallesDepuisBloc -BlocLignes $blocDpc
            if ($statsDpc) {
                $statsDpc.top_modules = Get-TopModulesDepuisBloc -BlocLignes $blocDpc
                $resultat.dpc = $statsDpc
            }
        }
        if ($blocInterrupt) {
            $statsInterrupt = Get-StatsIntervallesDepuisBloc -BlocLignes $blocInterrupt
            if ($statsInterrupt) {
                $statsInterrupt.top_modules = Get-TopModulesDepuisBloc -BlocLignes $blocInterrupt
                $resultat.interrupt = $statsInterrupt
            }
        }

        if (-not $resultat.dpc -and -not $resultat.interrupt) {
            $resultat.raison = "Aucune ligne d'intervalle reconnue dans le rapport (bloc(s) trouve(s) mais vide(s) ou format inattendu)."
        }
    }
    catch {
        # Garde-fou final : le post-traitement ne doit jamais faire echouer
        # le script, quelle que soit la cause (format inattendu, etc.).
        $resultat.raison = "Echec du parsing du rapport dpcisr : $($_.Exception.Message)"
        $resultat.dpc = $null
        $resultat.interrupt = $null
    }

    return $resultat
}

# --- Horodatage et noms de fichiers, fixes avant toute capture --------------

$horodatageDebut = Get-Date
$horodatageFichier = $horodatageDebut.ToString("yyyyMMdd-HHmmss")
$etlPath = Join-Path $etlDir "$Scenario-$horodatageFichier.etl"
$rapportDpcIsrPath = Join-Path $etlDir "$Scenario-$horodatageFichier-dpcisr.txt"

# --- M1 : demarrage de la capture xperf, AVANT toute attente -----------------
# La trace doit encadrer l'integralite de la fenetre de mesure (specification,
# section Protocole, point 5) : demarree ici, elle sera arretee juste apres la
# fin de l'attente, plus bas dans ce script.

$m1Resultat = [ordered]@{
    statut                 = "NON_MESURE"
    raison                 = $null
    chemin_xperf           = $null
    chemin_etl             = $null
    chemin_rapport_dpcisr  = $null
    indicateurs            = $null
}
$captureXperfActive = $false

$xperfPath = Get-XperfExecutable
$m1Resultat.chemin_xperf = $xperfPath

if (-not $estAdmin) {
    $m1Resultat.raison = "Script non execute en tant qu'administrateur : xperf exige l'elevation. Les autres mesures se poursuivent."
    Write-Host ""
    Write-Host "M1 : NON_MESURE ($($m1Resultat.raison))" -ForegroundColor Yellow
}
elseif (-not $xperfPath) {
    $m1Resultat.raison = "xperf introuvable (ni dans le PATH, ni a l'emplacement standard du Windows Performance Toolkit). Les autres mesures se poursuivent."
    Write-Host ""
    Write-Host "M1 : NON_MESURE ($($m1Resultat.raison))" -ForegroundColor Yellow
}
else {
    Write-Host ""
    Write-Host "M1 : demarrage de la capture xperf (PROC_THREAD+LOADER+DPC+INTERRUPT)..."
    $demarrage = Start-CaptureXperf -XperfPath $xperfPath

    if (-not $demarrage.demarree) {
        # Garde-fou de securite : la session de trace noyau ETW est UNIQUE sur
        # la machine. On ne sait pas distinguer de facon fiable, a travers les
        # locales Windows, un simple echec d'un conflit avec une capture deja
        # en cours -- on traite donc tout echec de "-on" comme un conflit
        # potentiel et on NE TENTE JAMAIS "xperf -stop" de notre propre chef :
        # ce serait detruire les donnees d'une capture eventuellement en
        # cours ailleurs. On s'arrete ici, avant d'ecrire quoi que ce soit.
        Write-Error @"
xperf -on a echoue. Sortie de xperf :
$($demarrage.sortie)

Cause probable : une session de trace noyau (NT Kernel Logger) est deja active
sur cette machine (elle est unique par machine). Ce script ne l'arrete pas de
lui-meme : c'est a l'operateur de decider s'il arrete la capture en cours
(xperf -stop) avant de relancer ce script. Rien n'a ete ecrit.
"@
        exit 1
    }

    $captureXperfActive = $true
    Write-Host "M1 : capture demarree, sera arretee en fin de mesure."
}

# --- Snapshot de debut --------------------------------------------------------

$snapshotDebut = $null
if ($processeCible) {
    $snapshotDebut = Get-ProcessSnapshot -Process $processeCible
}

# --- M2, mesuree de facon sequentielle avant l'attente principale -----------

$totalSecondes = [Math]::Max(1, $DurationMinutes * 60)
$dureeCaptureM2 = [Math]::Max(10, [Math]::Min(60, $totalSecondes - 5))

# M2 est mesuree de facon sequentielle (pas en arriere-plan) : approche
# simple et fiable, powercfg /energy bloque de toute facon pendant sa duree
# de capture, qui est deduite de la duree totale d'attente ci-dessous. Elle se
# deroule a l'interieur de la fenetre couverte par la capture xperf (M1).
$m2Resultat = Measure-TimerResolution -EstAdmin $estAdmin -DureeCaptureSecondes $dureeCaptureM2 -NomProcessCible $ProcessName

# --- Attente avec decompte visible -------------------------------------------

$finPrevue = $horodatageDebut.AddSeconds($totalSecondes)
Write-Host ""
Write-Host "Attente jusqu'a $($finPrevue.ToString('HH:mm:ss')) (duree totale : $DurationMinutes min)..."

while ((Get-Date) -lt $finPrevue) {
    $restant = ($finPrevue - (Get-Date)).TotalSeconds
    if ($restant -le 0) { break }
    $ecoule = $totalSecondes - $restant
    $pourcent = [Math]::Min(100, [Math]::Max(0, [int](($ecoule / $totalSecondes) * 100)))
    Write-Progress -Activity "Mesure $Scenario en cours" -Status "Temps restant : $([int]$restant) s" -PercentComplete $pourcent
    Start-Sleep -Seconds ([Math]::Min(2, [Math]::Max(0.1, $restant)))
}
Write-Progress -Activity "Mesure $Scenario en cours" -Completed

$horodatageFin = Get-Date
$dureeReelleSecondes = ($horodatageFin - $horodatageDebut).TotalSeconds

# --- Snapshot de fin ----------------------------------------------------------

$snapshotFin = $null
if ($processeCible) {
    # Re-verifie que le processus est toujours le meme (meme PID) : s'il a
    # disparu entre-temps, on le signale plutot que d'inventer une valeur.
    $encoreLa = Get-Process -Id $processeCible.Id -ErrorAction SilentlyContinue
    if ($encoreLa) {
        $snapshotFin = Get-ProcessSnapshot -Process $processeCible
    }
    else {
        Write-Host "Attention : le processus PID $($processeCible.Id) a disparu avant la fin de la mesure." -ForegroundColor Yellow
    }
}

# --- M1 : arret de la capture xperf et post-traitement dpcisr ----------------
# N'arrete QUE la session demarree par ce script (voir $captureXperfActive) :
# jamais une capture demarree ailleurs.

if ($captureXperfActive) {
    Write-Host ""
    Write-Host "M1 : arret de la capture xperf..."
    $arret = Stop-CaptureXperf -XperfPath $xperfPath -EtlPath $etlPath

    if (-not $arret.arretee) {
        $m1Resultat.statut = "NON_MESURE"
        $m1Resultat.raison = "Echec de l'arret de la capture xperf. Sortie : $($arret.sortie)"
        Write-Host "M1 : NON_MESURE ($($m1Resultat.raison))" -ForegroundColor Yellow
    }
    else {
        $m1Resultat.chemin_etl = $etlPath
        Write-Host "M1 : trace ecrite ($etlPath), post-traitement dpcisr..."
        $postTraitement = Invoke-DpcIsrReport -XperfPath $xperfPath -EtlPath $etlPath -RapportPath $rapportDpcIsrPath

        if ($postTraitement.reussi) {
            $m1Resultat.statut = "MESURE"
            $m1Resultat.chemin_rapport_dpcisr = $rapportDpcIsrPath
            Write-Host "M1 : MESURE (rapport dpcisr : $rapportDpcIsrPath)"
        }
        else {
            $m1Resultat.statut = "MESURE_PARTIEL"
            $m1Resultat.raison = "Trace .etl ecrite mais le post-traitement dpcisr a echoue. Sortie : $($postTraitement.sortie)"
            Write-Host "M1 : MESURE_PARTIEL ($($m1Resultat.raison))" -ForegroundColor Yellow
        }
    }
}

# --- M1 : extraction des indicateurs chiffres depuis le rapport dpcisr ------
# Appelee inconditionnellement (elle gere elle-meme l'absence du rapport,
# voir Get-IndicateursDpcIsr) : ne fait jamais echouer le script.
$m1Resultat.indicateurs = Get-IndicateursDpcIsr -RapportPath $rapportDpcIsrPath
if ($m1Resultat.indicateurs.raison) {
    Write-Host "M1 indicateurs : NON_DISPONIBLES ($($m1Resultat.indicateurs.raison))" -ForegroundColor Yellow
}
else {
    Write-Host "M1 indicateurs : extraits (DPC et/ou Interrupt)."
}

# --- Calcul des deltas M3/M4/M5 ----------------------------------------------

$m3 = $null
$m4 = $null
$m5 = $null

if ($snapshotDebut -and $snapshotFin) {
    $deltaMs = $snapshotFin.temps_cpu_cumule_ms - $snapshotDebut.temps_cpu_cumule_ms
    $m3 = [ordered]@{
        temps_cpu_debut_ms   = $snapshotDebut.temps_cpu_cumule_ms
        temps_cpu_fin_ms     = $snapshotFin.temps_cpu_cumule_ms
        delta_ms             = $deltaMs
        delta_pourcent_un_coeur = if ($dureeReelleSecondes -gt 0) { [Math]::Round(($deltaMs / 1000.0) / $dureeReelleSecondes * 100.0, 4) } else { $null }
    }

    $deltaCtx = $snapshotFin.changements_contexte - $snapshotDebut.changements_contexte
    $m4 = [ordered]@{
        changements_contexte_debut = $snapshotDebut.changements_contexte
        changements_contexte_fin   = $snapshotFin.changements_contexte
        delta                      = $deltaCtx
    }

    $m5 = [ordered]@{
        threads_debut = $snapshotDebut.nombre_threads
        threads_fin   = $snapshotFin.nombre_threads
        handles_debut = $snapshotDebut.nombre_handles
        handles_fin   = $snapshotFin.nombre_handles
    }
}

# --- Assemblage du resultat ----------------------------------------------------

$resultat = [ordered]@{
    scenario                  = $Scenario
    duree_prevue_minutes      = $DurationMinutes
    duree_reelle_secondes     = [Math]::Round($dureeReelleSecondes, 3)
    horodatage_debut          = $horodatageDebut.ToString("o")
    horodatage_fin            = $horodatageFin.ToString("o")
    process_name              = $ProcessName
    process_attendu           = $processusAttendu
    process_trouve            = [bool]$processeCible
    process_id                = if ($processeCible) { $processeCible.Id } else { $null }
    contexte_machine          = $contexteMachine
    m1_latence_dpc_isr        = $m1Resultat
    m2_resolution_timer       = $m2Resultat
    m3_temps_cpu_cumule       = $m3
    m4_changements_contexte   = $m4
    m5_threads_handles        = $m5
}

$fichierSortie = Join-Path $outDirResolved "bench-$Scenario-$horodatageFichier.json"

$resultat | ConvertTo-Json -Depth 10 | Set-Content -LiteralPath $fichierSortie -Encoding utf8

# --- Resume console ------------------------------------------------------------

Write-Host ""
Write-Host "=== Resume $Scenario ===" -ForegroundColor Cyan
Write-Host "Duree reelle       : $([Math]::Round($dureeReelleSecondes, 1)) s"
$descriptionProcessus = if ($processeCible) { "$ProcessName (PID $($processeCible.Id))" } else { "aucun (S0)" }
Write-Host "Processus mesure   : $descriptionProcessus"
Write-Host "M1 latence DPC/ISR : $($m1Resultat.statut)"
if ($m1Resultat.indicateurs -and $m1Resultat.indicateurs.dpc) {
    $d = $m1Resultat.indicateurs.dpc
    Write-Host "  DPC : mediane $($d.mediane_us_par_seconde) us/s, max $($d.max_us_par_seconde) us/s a t=$($d.seconde_du_max) s (pire coeur $($d.pire_coeur_us_dans_le_max) us)"
}
if ($m1Resultat.indicateurs -and $m1Resultat.indicateurs.interrupt) {
    $r = $m1Resultat.indicateurs.interrupt
    Write-Host "  Interrupt : mediane $($r.mediane_us_par_seconde) us/s, max $($r.max_us_par_seconde) us/s a t=$($r.seconde_du_max) s (pire coeur $($r.pire_coeur_us_dans_le_max) us)"
}
Write-Host "M2 resolution timer: $($m2Resultat.statut)"
if ($m3) {
    Write-Host "M3 CPU cumule      : delta $($m3.delta_ms) ms ($($m3.delta_pourcent_un_coeur) % d'un coeur)"
}
else {
    Write-Host "M3 CPU cumule      : n/a (S0)"
}
if ($m4) {
    Write-Host "M4 changements ctx : delta $($m4.delta)"
}
else {
    Write-Host "M4 changements ctx : n/a (S0)"
}
if ($m5) {
    Write-Host "M5 threads/handles : threads $($m5.threads_debut) -> $($m5.threads_fin), handles $($m5.handles_debut) -> $($m5.handles_fin)"
}
else {
    Write-Host "M5 threads/handles : n/a (S0)"
}
Write-Host "Fichier ecrit      : $fichierSortie"
Write-Host ""
