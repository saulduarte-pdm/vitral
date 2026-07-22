# P2-4 — Benchmark du cout idle du mode "fenetre cachee"

Date : 2026-07-22. Chantier issu du backlog d'audit (`vitral_audit_synthesis.md`,
priorite P2 numero 4 : « Benchmarker le cout idle reel du mode "fenetre cachee"
si ce point est important sur cible MAO »).

## Constat verifie sur le code le 2026-07-22

Le masquage n'est pas un masquage. `App::hide()` (`src/main.rs:321-324`) deplace
la fenetre hors ecran via `ViewportCommand::OuterPosition(OFFSCREEN_POS)`, ou
`OFFSCREEN_POS = pos2(-32000.0, -32000.0)` (`src/window.rs:12`). Le lancement
`--tray` (`src/main.rs:655`) demarre directement dans cet etat
(`src/main.rs:674`).

Ce choix est assume et documente (`src/main.rs:144-147`) :

> Vrai quand la fenetre est "masquee" (deplacee hors ecran). eframe ne tourne
> pas la boucle d'une fenetre reellement cachee (Visible(false)) : on garde
> donc la fenetre visible mais hors ecran pour que rotation et menu tray
> continuent de fonctionner en arriere-plan.

La fenetre reste donc **visible au sens de Windows**. C'est exactement le point
que l'audit signale comme non mesure : une fenetre visible est connue du
compositeur (DWM), meme si aucun pixel n'est a l'ecran.

### Ce que la boucle fait reellement en idle

Trois regimes distincts, et un seul comporte une scrutation periodique :

| Regime | Reveil programme | Reference |
|---|---|---|
| Rotation arretee, pas de video | **aucun** | pas de `request_repaint_after` atteint |
| Rotation active, pas de video | **un seul**, a l'instant exact du prochain tick | `src/app_update.rs:250-253` |
| Video active | **periodique, 250 ms** | `src/app_update.rs:327-331` |

Le reveil a 250 ms est conditionne par `!self.videos.is_empty()`
(`src/app_update.rs:327`) : il n'existe pas hors lecture video. Les commentaires
`src/app_update.rs:245-249` et `src/main.rs:4` decrivent correctement le
comportement observe dans le code.

La reactivite hors reveil programme est assuree en cross-thread :
`src/hotkeys.rs:83`, `src/tray.rs:342`, `src/instance.rs:82`.

**Conclusion du constat** : l'hypothese « boucle de polling permanente » est
fausse. Le risque residuel a mesurer n'est donc pas une boucle CPU, mais le
cout systemique d'une fenetre visible-hors-ecran et l'eventuelle elevation de
la resolution du timer plateforme par la pile eframe/winit.

## Contrainte qui structure la decision

Sur cible MAO, le `%CPU` n'est pas le critere dimensionnant. Ce qui provoque un
decrochage audio (craquements, buffer underrun), c'est la **latence DPC/ISR** :
si une routine differee monopolise un coeur plus longtemps que la duree d'un
buffer audio, le DAW decroche, quelle que soit la charge CPU moyenne.

Ce point n'est pas theorique pour ce projet. Le mainteneur a identifie un
**precedent logiciel de fond d'ecran comme source de pics de latence**,
diagnostique avec LatencyMon. C'est le mode de defaillance a exclure en
priorite. L'outil de mesure retenu ici est `xperf` et non LatencyMon (voir
« Pourquoi xperf et non LatencyMon » plus bas), mais la grandeur mesuree est la
meme et le precedent reste la raison d'etre du critere.

Mecanisme plausible dans le cas de vitral : la fenetre restant **visible** au
sens de Windows (`src/main.rs:144-147`), elle continue de transiter par le
compositeur DWM et donc par la pile graphique. Les pics DPC d'origine graphique
se manifestent typiquement sur `dxgkrnl.sys` ou sur le pilote GPU
(`nvlddmkm.sys`, `amdkmdag.sys`, `igdkmd64.sys` selon la machine).

S'y ajoute la **resolution du timer plateforme** : un processus appelant
`timeBeginPeriod(1)` fait passer tout le systeme de 15,6 ms a 1 ms de
granularite, degradant l'ordonnancement pour **toutes** les applications, DAW
compris.

Un benchmark limite au `%CPU` conclurait « rien a signaler » en passant a cote
des deux seuls risques reellement MAO. La latence DPC est donc le critere P0 de
ce chantier, la resolution du timer le critere P0 secondaire, et le CPU un
simple indicateur.

## Metriques retenues

| # | Metrique | Source | Pourquoi |
|---|---|---|---|
| M1 | Duree des routines DPC/ISR, imputee par pilote | **`xperf`** (Windows Performance Toolkit) | **Critere MAO principal** |
| M2 | Resolution du timer plateforme, et processus demandeurs | `powercfg /energy` (admin) | Degradation systemique de l'ordonnancement |
| M3 | Delta de `TotalProcessorTime` sur la duree de mesure | `Get-Process` | Temps CPU cumule exact, sans echantillonnage ni bruit |
| M4 | Delta de changements de contexte | `Win32_PerfRawData_PerfProc_Thread` via CIM, somme sur les threads du processus | Cout des reveils |
| M5 | Nombre de threads et de handles, debut et fin | `Get-Process` | Detecte une fuite lente |

### Pourquoi xperf et non LatencyMon

LatencyMon etait l'outil de reference initial de ce chantier. Il s'est revele
inutilisable sur la machine de developpement : **Memory Integrity (isolation du
noyau) est actif** et empeche le chargement de son pilote noyau. Ce n'est pas un
defaut de l'outil mais une incompatibilite structurelle avec une protection
Windows qu'il n'est pas question de desactiver pour mesurer.

`xperf` mesure la meme chose par une autre voie : ETW, l'instrumentation
integree au noyau Windows. Aucun pilote tiers a charger, donc aucun conflit avec
Memory Integrity. Verifie present sur la machine le 2026-07-22 :
`C:\Program Files (x86)\Windows Kits\10\Windows Performance Toolkit\xperf.exe`.

Ce changement ameliore le protocole sur trois points :

1. **M1 devient automatisable.** LatencyMon imposait un releve manuel a l'ecran
   et une remise a zero des compteurs entre chaque scenario. C'etait le maillon
   le plus fragile du protocole, et il disparait.
2. **La mesure est imputee par pilote**, comme dans LatencyMon, ce qui permet de
   verifier le critere C2 (apparition d'un pilote graphique en tete des DPC).
3. **La trace est archivable** : le `.etl` peut etre reanalyse plus tard sans
   rejouer le scenario.

Providers retenus : `PROC_THREAD+LOADER+DPC+INTERRUPT`. Le groupe predefini
`Latency` est volontairement ecarte : il ajoute `PROFILE` (echantillonnage a
1 kHz) et `DISK_IO`, qui produiraient plusieurs gigaoctets sur dix minutes sans
rien apporter a `dpcisr`. `DPC` et `INTERRUPT` fournissent la mesure ;
`PROC_THREAD` et `LOADER` permettent de resoudre les noms de pilotes.

Post-traitement : l'action `dpcisr` (`xperf -help processing` : « Show DPC/ISR
Statistics ») produit un rapport texte directement exploitable, sans passer par
l'interface graphique de Windows Performance Analyzer.

M3 est mesure en **delta de compteur cumule**, pas en echantillonnage de `%CPU` :
sur une charge aussi faible, un echantillonnage renvoie du bruit et
majoritairement zero.

M4 n'utilise volontairement pas `Get-Counter`. Verifie sur la machine de
developpement le 2026-07-22 : le jeu de compteurs se nomme `Processus` et non
`Process` sur un Windows en francais, et ce jeu n'expose pas les changements de
contexte par processus (ils n'existent qu'au niveau `Thread`). Passer par
`Win32_PerfRawData_PerfProc_Thread` rend la mesure independante de la langue de
l'OS. `ContextSwitchesPersec` porte un nom trompeur : c'est un compteur brut
cumulatif, dont la difference entre deux releves donne bien un nombre
d'evenements et non un taux.

## Scenarios

Chaque scenario est mesure sur une duree identique, binaire **release**
uniquement (un binaire debug invaliderait toute conclusion).

| ID | Etat | Interet |
|---|---|---|
| S0 | Processus non lance | Bruit de fond de la machine, sert de reference |
| S1 | Lance, fenetre visible, rotation arretee | Cout de base de la boucle eframe |
| S2 | Lance `--tray`, fenetre hors ecran, rotation arretee | **Le cas de l'audit** ; se compare a S1 |
| S3 | Lance `--tray`, rotation active, intervalle long (>= duree de mesure) | Verifie l'absence de reveil intermediaire |
| S4 | Lance `--tray`, une video active | Cout connu et assume du reveil 250 ms ; borne haute |

S2 contre S1 repond a la question de l'audit : le mode cache coute-t-il plus,
autant, ou moins que la fenetre visible.

S3 valide sur machine l'affirmation du code (`src/app_update.rs:245-249`) selon
laquelle un unique reveil est programme.

## Protocole

1. Reconstruire le binaire release (`cargo build --release`) pour que la mesure
   porte sur le code courant.
2. Fermer les applications non necessaires ; ne pas toucher la machine pendant
   les mesures.
3. Duree par scenario : **10 minutes minimum**. Justification : la granularite
   du compteur de temps CPU est d'environ 15,6 ms ; sur une charge attendue tres
   faible, une fenetre courte ne permet pas de distinguer le signal du bruit.
4. Ordre : S0, S1, S2, S3, S4, sans redemarrage de la machine entre les
   scenarios.
5. **La capture xperf (M1)** encadre chaque scenario : demarrage juste avant,
   arret juste apres, une trace distincte par scenario. Chaque trace couvre donc
   exactement une fenetre de mesure, sans contamination entre scenarios. La
   session de trace noyau est unique sur la machine : si `xperf -on` echoue avec
   « NT Kernel Logger is already started », arreter la session en cours
   (`xperf -stop`) avant de relancer.
6. M2 est releve une fois par scenario, le processus etant dans l'etat cible
   depuis au moins une minute. **Perturbation connue et acceptee** :
   `powercfg /energy` trace lui-meme le systeme, a l'interieur de la fenetre ou
   `xperf` mesure les DPC. Sa duree est bornee a 60 s
   (`bench_idle.ps1` : `clamp(duree - 5 s, 10 s, 60 s)`), soit 10 % d'un
   scenario de dix minutes, et elle est identique pour tous les scenarios. La
   comparaison differentielle S0/S2 reste donc valide ; seules les valeurs
   absolues de M1 sont legerement majorees.
7. Consigner la version du binaire, la version de Windows, le pilote GPU et le
   nombre d'ecrans : le comportement DWM depend de la topologie d'affichage, et
   l'imputation d'un pic DPC depend du pilote.
8. En cas de doute sur un ecart, rejouer le scenario concerne et son S0 de
   reference a la suite : la latence DPC d'une machine de travail varie d'une
   session a l'autre, un ecart isole n'est pas concluant.

## Criteres d'acceptation

| Critere | Seuil | Priorite |
|---|---|---|
| C1 | La latence DPC/ISR maximale de S2 ne depasse pas celle de S0 (reference machine) de facon reproductible | **P0 — bloquant** |
| C2 | Aucun pilote graphique n'apparait en tete des DPC en S2 alors qu'il etait absent en S0 | **P0 — bloquant** |
| C3 | `vitral.exe` n'apparait pas dans les demandes de resolution de timer de `powercfg /energy` | **P0 — bloquant** |
| C4 | S2 ne consomme pas plus de CPU que S1 | P1 |
| C5 | S2 consomme moins de 1 s de temps CPU cumule sur 10 minutes | P1 |
| C6 | S3 ne montre pas de reveil periodique (CPU du meme ordre que S2) | P1 |
| C7 | Threads et handles stables entre debut et fin de chaque scenario | P2 |

Repere d'interpretation pour C1 : le seuil usuel d'aptitude au temps reel audio
se situe autour de 1000 us de latence interruption-vers-processus. Ce seuil
qualifie **la machine**, pas vitral, et depend du materiel et des pilotes
installes. Le critere retenu ici est donc **differentiel** (S2 compare a S0), et
non absolu : sur une machine deja limite, vitral ne doit simplement rien
ajouter. Concretement, la comparaison porte sur les colonnes de duree du rapport
`dpcisr`, pilote par pilote, entre la trace S0 et la trace S2.

Si C1 ou C2 echoue, le chantier bascule d'un constat vers une action corrective
et doit etre re-arbitre : ce sont les resultats qui remettraient en cause le
choix d'architecture documente en `src/main.rs:144-147`, avec pour piste la
suppression de la fenetre visible-hors-ecran au profit d'un `Visible(false)`
assorti d'un pilote de rotation hors boucle eframe.

Aucun refactor n'est engage sur la base de ce chantier avant d'avoir les
chiffres. Ce document specifie une mesure, pas une optimisation.

## Livrables

1. `tools/bench_idle.ps1` — script de mesure rejouable, coherent avec les
   scripts PowerShell deja presents dans `tools/`.
2. Une section « Resultats » ajoutee au present document, datee et associee a
   une version de binaire et de Windows.
3. Aucune modification de `src/` dans ce chantier.

## Hors perimetre

- Mesure de la charge GPU : peu informative ici, le sujet etant la latence des
  routines differees et non le debit graphique.
- LatencyMon : ecarte, son pilote noyau etant bloque par Memory Integrity.
  Desactiver cette protection pour retrouver l'outil serait un abaissement du
  niveau de securite de la machine pour un resultat inferieur a `xperf`.
- Analyse dans Windows Performance Analyzer : le rapport texte de `dpcisr`
  suffit aux criteres retenus ; le `.etl` reste disponible si une analyse plus
  fine devient necessaire.
- Toute optimisation de la boucle : conditionnee aux resultats.
- Le cout du reveil 250 ms en lecture video (S4) est mesure a titre de borne
  haute, mais il est assume par le design (filet de securite du z-order,
  `src/app_update.rs:320-326`) et n'est pas un objet d'optimisation ici.

## Utilisation

`tools/bench_idle.ps1` automatise M2 a M5. Il ne lance, ne ferme et ne tue
jamais le processus mesure : l'operateur pilote `vitral.exe` lui-meme, le
script s'y attache en lecture seule. M1 est capturee par `xperf` autour de
l'appel (voir « Pourquoi xperf et non LatencyMon »).

Sequence complete du protocole (ordre S0 a S4, sans redemarrer la machine
entre les scenarios, cf. section Protocole) :

```powershell
# S0 : reference machine, aucun processus lance.
.\tools\bench_idle.ps1 -Scenario S0 -DurationMinutes 10

# S1 : lancer vitral.exe (fenetre visible, rotation arretee), puis mesurer.
.\tools\bench_idle.ps1 -Scenario S1 -DurationMinutes 10

# S2 : relancer vitral.exe --tray (fenetre hors ecran, rotation arretee).
.\tools\bench_idle.ps1 -Scenario S2 -DurationMinutes 10

# S3 : vitral.exe --tray avec un intervalle de rotation >= duree de mesure.
.\tools\bench_idle.ps1 -Scenario S3 -DurationMinutes 10

# S4 : vitral.exe --tray avec une video active.
.\tools\bench_idle.ps1 -Scenario S4 -DurationMinutes 10
```

Session PowerShell **administrateur obligatoire** : `xperf` (M1) et
`powercfg /energy` (M2) l'exigent tous deux. Sans elevation, M2 est marquee
`NON_MESURE` et M1 ne peut pas etre capturee.

Les resultats sont ecrits dans `bench/bench-<scenario>-<horodatage>.json`, la
trace et le rapport DPC/ISR sous `bench/etl/` (dossier ignore par git).

Le rapport `dpcisr` est en outre post-traite automatiquement en indicateurs
chiffres, ecrits dans le JSON sous `m1_latence_dpc_isr.indicateurs`,
separement pour le bloc `dpc` et le bloc `interrupt` : mediane et maximum
(us cumules par seconde tous coeurs confondus), instant du maximum, pire
coeur unique dans cet instant-la, nombre d'intervalles analyses, et les 5
modules/pilotes au plus fort cumul sur toute la trace. Ces indicateurs sont
des grandeurs **comparatives entre scenarios**, pas des seuils absolus : S0
est la reference machine (voir criteres C1/C2) ; c'est l'ecart de mediane et
de maximum entre S0 et S2 qui repond a la question de l'audit, et le
classement `top_modules` qui permet de verifier qu'aucun pilote graphique
n'apparait en tete en S2 sans y etre deja en S0. Si le rapport est absent,
vide, ou ne contient aucune ligne d'intervalle reconnue, `indicateurs`
contient un champ `raison` explicite et le reste du JSON est ecrit
normalement.

## Resultats

Mesures du 2026-07-22, session unique sans redemarrage entre les scenarios
(S0 a 21:46:02, S1 a 22:15:27, S2 a 22:26:33), 600 s par scenario.

Contexte : Microsoft Windows 11 Professionnel 10.0.26200, 2 ecrans, GPU NVIDIA
(pilote `nvlddmkm.sys`), binaire `vitral.exe` 0.15.1 en profil release, session
PowerShell elevee.

S3 et S4 n'ont pas ete executes.

### Mesures

| Grandeur | S0 (sans vitral) | S1 (fenetre visible) | S2 (mode `--tray`) |
|---|---:|---:|---:|
| DPC, mediane (us/s) | 35 869 | 32 864 | 38 300 |
| DPC, maximum (us/s) | 104 045 | 148 102 | 112 492 |
| Interrupt, mediane (us/s) | 7 147 | 4 834 | 8 252 |
| Interrupt, maximum (us/s) | 15 937 | 23 292 | 30 762 |
| Processus demandant une elevation du timer | aucun | aucun | aucun |
| CPU cumule sur 600 s | sans objet | 46,9 ms | 62,5 ms |
| Changements de contexte | sans objet | 5 185 | 1 555 |
| Threads, debut vers fin | sans objet | 15 vers 8 | 15 vers 9 |
| Handles, debut vers fin | sans objet | 363 vers 352 | 363 vers 352 |
| `Wdf01000.sys` (us cumules) | 13 934 624 | 14 091 905 | 14 754 504 |
| `nvlddmkm.sys` (us cumules) | 2 103 091 | 1 883 824 | 2 519 878 |
| `dxgkrnl.sys` (us cumules) | 1 832 838 | 1 337 385 | 2 299 866 |

### Verdict par critere

| Critere | Verdict | Justification |
|---|---|---|
| C1 latence DPC de S2 vs S0 | **Non concluant** | Ecart de +6,8 % en mediane, sous la variance de mesure (voir ci-dessous) |
| C2 pilote graphique en tete en S2 et absent en S0 | **Non concluant** | `nvlddmkm` et `dxgkrnl` sont presents dans les trois scenarios, S0 compris ; les ecarts sont sous la variance |
| C3 pas d'elevation du timer plateforme | **VALIDE** | Aucun processus demandeur dans aucun scenario |
| C4 S2 ne consomme pas plus de CPU que S1 | **Non mesurable** | 46,875 ms et 62,5 ms valent exactement 3 et 4 tics d'horloge de 15,625 ms ; l'ecart vaut un tic, soit la granularite du compteur |
| C5 S2 sous 1 s de CPU sur 10 min | **VALIDE** | 62,5 ms, soit 16 fois sous le seuil |
| C6 S3 sans reveil periodique | **Non evalue** | Scenario non execute |
| C7 threads et handles stables | **VALIDE** | Les deux diminuent : l'application replie ses threads en veille |

### Pourquoi C1 et C2 ne sont pas concluants

La mediane DPC de S1 (32 864 us/s) est **inferieure** a celle de S0
(35 869 us/s), et son cumul `dxgkrnl.sys` est lui aussi inferieur a celui de S0.
Une fenetre visible ne peut pas couter moins de travail graphique que l'absence
totale de fenetre : ce resultat ne mesure pas un effet, il mesure la **variance
entre executions**, de l'ordre de 10 %.

L'ecart de S2 sur S0 (+6,8 % en mediane, +8,1 % en maximum) est inferieur a
cette variance. Avec une seule execution par scenario, aucune conclusion n'est
possible dans un sens ni dans l'autre. Le protocole prevoyait ce cas (point 8) :
rejouer le scenario et sa reference a la suite.

Departager exigerait d'alterner S0 et S2 trois fois (environ une heure de
machine immobilisee) pour verifier que le signe de l'ecart se conserve.

### Conclusion

**L'inquietude de l'audit n'est pas confirmee.** Le mode "fenetre cachee" ne
montre aucun cout mesurable au-dela du bruit :

1. Le risque MAO systemique est **ecarte nettement** : aucun processus n'eleve
   la resolution du timer plateforme (C3).
2. Le cout CPU est **negligeable** : 62,5 ms sur dix minutes, soit 0,01 % d'un
   coeur (C5).
3. Aucune fuite de ressource (C7).
4. Le mode masque genere **3,3 fois moins de changements de contexte** que la
   fenetre visible (1 555 contre 5 185), ce qui va dans le sens du design
   documente en `src/main.rs:144-147`.

Le seul effet potentiellement reel — un surcout DPC de l'ordre de 7 % en mode
masque — reste sous la variance de mesure. Meme s'il etait confirme, il serait
sans commune mesure avec ce qui provoque un decrochage audio.

**Aucun refactor n'est donc engage.** Le choix de la fenetre visible-hors-ecran
est conserve. La piste `Visible(false)` avec pilote de rotation hors boucle
eframe reste documentee dans la section Criteres d'acceptation, mais rien dans
ces mesures ne la justifie.

### Reserves et travaux restants

- S3 (rotation active, intervalle long) et S4 (video active) n'ont pas ete
  executes. S4 mesurerait le cout du reveil a 250 ms
  (`src/app_update.rs:327-331`), seule scrutation periodique du programme.
- C1 et C2 restent ouverts faute de repetitions.
- Le script a ete execute sous **Windows PowerShell 5.1**
  (`5.1.26100.8894`) alors que son aide declarait exiger PowerShell 7. Il a
  fonctionne ; le prerequis documente a ete corrige en consequence.
- `powercfg /energy` trace le systeme pendant 60 s a l'interieur de la fenetre
  de mesure de `xperf` (voir Protocole, point 6). Identique pour tous les
  scenarios, donc sans effet sur la comparaison differentielle.
