# Protocole et reference d'empreinte au repos (2026-08-17)

> Critere de succes 13 du PRD ("La mesure d'empreinte au repos reste dans
> l'epaisseur du trait par rapport a la mesure de reference existante") et
> critere d'acceptation de la Phase 1 ("La mesure d'empreinte au repos est
> relevee et consignee comme reference du chantier"). Le PRD note deja, dans
> ses hypotheses : "Une mesure de reference de l'empreinte au repos existe
> deja et sert de comparatif." Ce document consigne cette reference et son
> protocole ; il n'introduit pas de nouvel outil.

## Protocole reproductible

Outil : `tools/bench_idle.ps1`, dont la specification complete est
`docs/archive/specs/2026-07-22-p2-4-benchmark-idle.md`. Session PowerShell elevee
requise (xperf et `powercfg /energy` l'exigent tous deux).

Cinq indicateurs, mesures sur une fenetre de duree fixe (10 minutes par
defaut - la specification justifie ce minimum par la granularite du
compteur de temps CPU, environ 15,6 ms) :

| Indicateur | Ce qu'il mesure | Outil |
|---|---|---|
| M1 | Latence des routines DPC/ISR, imputee par pilote | `xperf` (necessite des droits administrateur) |
| M2 | Resolution du timer plateforme et processus demandeurs | `powercfg /energy` (necessite des droits administrateur) |
| M3 | Delta de temps CPU cumule sur la fenetre de mesure | `Get-Process` |
| M4 | Delta de changements de contexte (tous threads du processus) | compteur `ContextSwitchesPersec` |
| M5 | Nombre de threads et de handles, debut et fin | `Get-Process` |

M1 est le plus important sur cible MAO : c'est une latence DPC/ISR excessive,
pas une charge CPU moyenne, qui provoque un decrochage audio (craquement,
buffer underrun) sur une station de production. Le mainteneur a deja
identifie un precedent logiciel de fond d'ecran comme source de pics de
latence, diagnostique avec LatencyMon ; `xperf` est l'outil retenu ici (voir
la specification, section "Pourquoi xperf et non LatencyMon", pour la
justification).

Cinq scenarios disponibles (`-Scenario`) :

| Scenario | Situation |
|---|---|
| S0 | Rien de lance (bruit de fond machine) |
| S1 | Fenetre visible, rotation arretee |
| **S2** | Mode `--tray`, rotation arretee - **le cas de l'audit** |
| S3 | Mode `--tray`, rotation active, intervalle long |
| S4 | Mode `--tray`, video active |

Reexecution : `.\tools\bench_idle.ps1 -Scenario S2 -DurationMinutes 10`
depuis la racine du depot, l'operateur ayant prealablement lance
`vitral.exe --tray`. Chaque execution ecrit un fichier `bench/bench-<Scenario>-<horodatage>.json` autonome et rejouable, plus (pour M1) une
trace `.etl` et un rapport `dpcisr` sous `bench/etl/`.

## Reference retenue pour ce chantier

Fichier : `bench/bench-S2-20260722-222633.json`, scenario S2 (le cas de
l'audit), duree reelle 600,002 secondes, binaire mesure `0.15.1` - la version
de depart du chantier de remise en ordre, confirmee par le champ
`contexte_machine.version_binaire_mesuree` du fichier lui-meme. C'est la
mesure la plus recente de ce scenario disponible dans `bench/` a l'ouverture
du chantier ; elle en devient la reference.

| Indicateur | Valeur de reference (S2, 0.15.1) |
|---|---|
| M1 - DPC, mediane us/s | 38300 |
| M1 - DPC, max us/s | 112492 |
| M1 - Interrupt, mediane us/s | 8252 |
| M1 - Interrupt, max us/s | 30762 |
| M3 - delta temps CPU cumule | 62,5 ms sur 600 s (0,0104 % d'un coeur) |
| M4 - delta changements de contexte | 1555 |
| M5 - threads (debut -> fin) | 15 -> 9 |
| M5 - handles (debut -> fin) | 363 -> 352 |

Contexte machine de la mesure : Windows 11 Professionnel 10.0.26200, 2 ecrans,
session elevee, `%CPU` non dimensionnant sur cette cible (voir la
specification) - c'est la latence DPC/ISR (M1) qui l'est.

## A l'usage des tranches suivantes

Le critere de succes 13 du PRD et le critere d'acceptation de la Phase 9
("La mesure d'empreinte au repos reste dans l'epaisseur du trait par rapport
a la reference de la Phase 1") et de la Phase 19 renvoient a la mesure
ci-dessus. Une nouvelle mesure S2 avec `tools/bench_idle.ps1`, comparee a ce
tableau, suffit a verifier ce critere - aucun nouvel outil a construire.

Rejouer la mesure demande une session administrateur et 10 minutes ; ce n'est
donc pas un test lance par `cargo test`, mais une verification manuelle a
executer aux points du plan qui l'exigent explicitement (fin du volet visuel
- Phase 9, et cloture du chantier - Phase 19).
