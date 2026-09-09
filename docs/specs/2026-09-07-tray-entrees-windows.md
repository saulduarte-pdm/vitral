# Spec — Entrées Vitral dupliquées dans Windows

**Date :** 2026-09-07
**Statut :** lot 1 constaté (2026-09-07) ; lot 2 code **stop** ; nettoyage des 4 chemins **gelé jusqu’à la publication**
**Fiche amont :** [`BACKLOG-TRAY-ENTREES-WINDOWS.md`](../BACKLOG-TRAY-ENTREES-WINDOWS.md)
**Observation :** 2026-09-03 — cinq lignes « Vitral » dans Paramètres → Personnalisation → Barre des tâches → Autres icônes de barre d'état système

## 0. Décisions prises

| Question | Décision |
|---|---|
| Premier geste | **Diagnostic lecture seule.** Aucun patch tray, aucun nettoyage registre, aucun changement d'installateur avant un compte-rendu écrit. |
| Objectif produit | **Une seule ligne** correspondant à l'installation active, après identification des quatre autres. |
| Bug Vitral ? | **Non présumé.** Plusieurs chemins d'exe (release, debug, worktrees `vitral-ui-*`, copies) suffisent à créer autant d'identités Windows. |
| GUID Shell / AUMID | Seulement si le diagnostic le justifie. Pas de GUID « pour voir ». |
| Tray riche / flyout / mono-instance | **Intacts.** |

## Problème

Windows 11 liste cinq interrupteurs nommés **Vitral**. Une seule installation fonctionne. Les autres sont des traces (ancien chemin, build de dev, worktree). L'utilisateur ne peut pas savoir laquelle est vivante, et un nettoyage à l'aveugle casse le tray actif.

## Cible

1. Chaque ligne « Vitral » a un **chemin d'exécutable** (ou une identité Shell) documenté.
2. Les orphelines sont soit retirées de façon contrôlée, soit classées inoffensives.
3. L'installation active reste **une** entrée après mise à jour, tant que le chemin d'install est stable.

## Lots

### Lot 1 — Cartographie non destructive (obligatoire)

**Méthode** (machine de l'utilisateur, pas CI) :

1. Noter le chemin du `vitral.exe` **actuellement lancé** (Gestionnaire des tâches → Propriétés, ou raccourci de démarrage).
2. Pour **chaque** ligne « Autres icônes » nommée Vitral, relever tout ce que Windows expose sans écriture : icône, interrupteur Afficher/Masquer, tooltip si visible.
3. Lecture registre **sans suppression** — clés typiques à inspecter (noms Windows, pas des cibles de patch) :
   - identités d'icônes de notification liées au chemin de l'exe ;
   - AppUserModelID si présent ;
   - comparaison avec `APP_NAME = "Vitral"` (`src/main.rs`) et le tooltip `"Vitral - …"` (`src/tray/construction.rs`, `src/tray/etat.rs`).
4. Inventaire local des exe possibles : `target\debug\vitral.exe`, `target\release\vitral.exe`, worktrees, anciennes copies.
5. Relire le code **sans le modifier** :
   - `TrayIconBuilder::new()` sans identifiant Windows explicite (`src/tray/construction.rs`) ;
   - garde mono-instance (`src/app_interface.rs`) — une instance vivante n'empêche pas Windows de retenir d'anciens chemins.

**Livrable du lot 1 :** une note (section « Constat » ajoutée en bas de cette spec, ou fiche datée) avec un tableau :

| # | Chemin exe (ou « introuvable ») | Icone play/pause ? | Toujours sur disque ? | Verdict |
|---|---|---|---|---|
| 1 | … | … | oui/non | active / orpheline / worktree |

**Interdit au lot 1 :** `reg delete`, édition de `NotifyIconSettings`, recréation du `TrayIcon`, changement de tooltip, GUID.

### Lot 2 — Stratégie (seulement après le tableau)

Départager **une** piste, dans cet ordre :

1. **Orphelines de chemin** — l'exe n'existe plus : nettoyage **contrôlé**, une ligne à la fois, avec export registre avant. Objectif : retirer l'identité morte, pas « toutes les clés Vitral ».
2. **Plusieurs chemins vivants** — documenter que c'est le mode dev (debug + release + worktree). Pas de code. Recommandation d'usage : un seul `vitral.exe` lancé, worktrees éteints.
3. **Même chemin, plusieurs identités** — alors seulement : AUMID stable et/ou GUID d'icône de notification, posé à la construction du tray. Recette : désinstaller / relancer / mettre à jour **sans** nouvelle ligne.

Toute solution doit conserver : mono-instance, icône play/pause, menu clic droit, flyout clic gauche, préférences (`config.json`, profils, thèmes).

### Lot 3 — Nettoyage à la publication (gelé)

Pas dans le sprint. Déclencheur : app terminée + `docs/RELEASE-0.16.0.md`. Procédure, clés registre et chemins à retirer : [`BACKLOG-TRAY-ENTREES-WINDOWS.md`](../BACKLOG-TRAY-ENTREES-WINDOWS.md) § Nettoyage à la publication. Une clé à la fois, `reg export` avant. Pas de GUID.

## Hors périmètre (toute la spec)

- Patch du tray riche, du flyout, du menu, de la rotation.
- Suppression manuelle « pour voir » des quatre interrupteurs.
- Chantier installateur (raccourci, désinstalleur) tant que le lot 1 n'est pas écrit.
- Forcer un GUID dans `TrayIconBuilder` au lot 1.

## Critères d'acceptation

- [x] Lot 1 : tableau à 5 lignes (ou N observées) avec chemin ou « introuvable » pour chacune.
- [ ] Lot 3 (publication) : une seule ligne Vitral pour l’exe publié ; 4 chemins extra retirés une clé à la fois.
- [ ] Aucune régression tray / flyout / rotation / mono-instance / préférences.
- [ ] Pas de force-push, pas de `--amend` registre sans sauvegarde.

## Relance

Partir de cette spec + la fiche backlog. Relire `src/tray/construction.rs` et la garde dans `src/app_interface.rs`. Diagnostic **avant** tout patch.

## Constat (2026-09-07)

Lecture seule. Aucune écriture registre, aucun patch `src/tray`. Instance vivante : PID 37484 → `<session>\target\release\vitral.exe` (recompilé 13:00). Aucun worktree `vitral-ui-*`. `Get-StartApps` : aucune entrée Vitral (pas d’AUMID Start).

Les 5 lignes « Autres icônes » du 2026-09-03 correspondent aux **5 clés** `HKCU\Control Panel\NotifyIconSettings` dont `ExecutablePath` contient `vitral` (insensible à la casse). `IconName` est vide sur les cinq. `UID` = 2 et `IsPromoted` = 1 pour toutes : Windows distingue par **chemin d’exe**, pas par un GUID Shell.

| # | Chemin exe (ou introuvable) | Play/pause ? | Sur disque ? | Verdict |
|---|---|---|---|---|
| 1 | `<session>\target\release\vitral.exe` | IconName vide ; instance **vivante** (icône RGBA tray-icon) | oui (2026-09-07 13:00) | **active** |
| 2 | `<session>\target\debug\vitral.exe` | IconName vide | oui (2026-09-04 10:16) | debug du dépôt |
| 3 | `<session>\Apps\<copie-locale>\2930a92\release\vitral.exe` | IconName vide | oui (2026-08-28 22:28) | copie snapshot |
| 4 | `<session>\Apps\<copie-locale>\2930a92-dossiers\release\vitral.exe` | IconName vide | oui (2026-08-28 23:56) | copie snapshot |
| 5 | `<session>\AppData\Local\Temp\<cache-local>\<id>\cargo-target\release\vitral.exe` | IconName vide | oui (2026-08-28 19:34) | cache sandbox Cursor |

`rg` GUID/AUMID (`with_id` / `Guid` / `AUMID` / `AppUserModel` dans `src/tray`, `src/main.rs`, `src/app_interface.rs`) : **aucun hit**. `TrayIconBuilder::new()` (`src/tray/construction.rs` L128–L134) : `with_menu` + `with_menu_on_left_click(false)` + `with_tooltip("Vitral - …")` + `with_icon` — pas de `with_id`. Garde mono-instance : mutex `Local\Vitral_SingleInstance` (`src/instance.rs`) ; une instance vivante n’empêche pas Windows de retenir d’anciens chemins.

Décision lot 2 (sprint) : **multi-chemins dev** (piste B). Cinq chemins distincts, tous encore sur disque → pas d’orphelines ; pas « même chemin, plusieurs identités » → **pas d’AUMID / GUID**. Lot 2 code : **stop**.

**Lot 3 — Nettoyage à la publication** (gelé) : une fois l’app terminée, dans `docs/RELEASE-0.16.0.md`. Retirer les 4 identités non publiées (debug, deux snapshots `<copie-locale>`, sandbox Cursor), **une clé à la fois**, avec `reg export` avant. Procédure et clés : [`BACKLOG-TRAY-ENTREES-WINDOWS.md`](../BACKLOG-TRAY-ENTREES-WINDOWS.md) § Nettoyage à la publication. Recette : une seule ligne Vitral pour l’exe publié.
