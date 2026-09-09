# Backlog — Entrées Vitral dupliquées dans Windows

**Statut :** lot 1 **constaté** (2026-09-07). Nettoyage des chemins **gelé** jusqu’à la publication.  
**Date d’observation :** 2026-09-03.  
**Spec :** [`specs/2026-09-07-tray-entrees-windows.md`](specs/2026-09-07-tray-entrees-windows.md) (tableau Constat).  
**Périmètre actuel :** aucun patch tray, aucun `reg delete`, aucun GUID. Le nettoyage machine se fait **une fois l’app terminée**, dans la préparation de publication (`docs/RELEASE-0.16.0.md`).

## Observation

Dans Windows 11 :

**Paramètres → Personnalisation → Barre des tâches → Autres icônes de barre d'état système**

cinq lignes portent le nom **Vitral**. Identifiées le 2026-09-07 : une **active** (`target\release`), plus debug, deux snapshots `<copie-locale>`, un cache sandbox Cursor. Les quatre extra se nettoient **à la publication**, pas maintenant.

Capture : liste Windows des icônes système (cinq libellés identiques « Vitral », icônes et interrupteur Afficher/Masquer par ligne).

## Classement

- Diagnostic (origine des 5 lignes) : **fait**.
- Nettoyage des 4 chemins non publiés : **prévu à la publication**, pas pendant le sprint.
- **Hors périmètre** du tray / flyout / rotation / GUID. Pas de `reg delete` avant la checklist release.

## Contexte code (état au 2026-09-03, lecture seule)

Points d’ancrage utiles *quand* le chantier sera ouvert — pas des cibles de patch aujourd’hui :

- Identité affichée : constante `APP_NAME = "Vitral"` (`src/main.rs`).
- Construction de l’icône tray : `TrayIconBuilder::new()` sans identifiant Windows explicite (pas de GUID Shell posé dans Vitral). Tooltip `"Vitral - …"`, icône RGBA 32×32, menu droit, clic gauche sans menu (`src/tray/construction.rs`).
- Icônes play/pause : `src/tray/icones.rs`.
- Fenêtre native `eframe::run_native(APP_NAME, …)` (`src/main.rs`).
- Garde **mono-instance** : `src/app_interface.rs` (commentaire et champ `instance`). Une seule instance *vivante* n’empêche pas Windows de *retenir* d’anciennes identités tray.

Windows associe en général une ligne « Autres icônes » à une **identité persistante** (chemin d’exécutable, parfois AppUserModelID / GUID d’icône de notification), pas seulement au nom « Vitral ». Plusieurs chemins = plusieurs lignes, même si le binaire s’appelle encore Vitral.

## Nettoyage à la publication (gelé)

**Déclencheur :** app terminée **et** préparation de `docs/RELEASE-0.16.0.md` (smoke + zip). Pas avant.

Windows garde une identité par **chemin d’exe** dans `HKCU\Control Panel\NotifyIconSettings`. Les copies debug / snapshot / sandbox existent encore sur disque : les lignes restent, même sans processus. Un GUID ne fusionne pas cinq chemins.

**Garder** l’identité de l’install publiée. Aujourd’hui : `<session>\target\release\vitral.exe` (clé `<id>`). Si la publication pose l’exe **ailleurs**, ce nouveau chemin devient l’unique ligne à conserver — `target\release` passe alors dans la liste à retirer.

**Retirer** (machine de prep, **une** clé à la fois, jamais une boucle sur « Vitral ») :

| Chemin | Clé NotifyIconSettings (2026-09-07) |
|--------|-------------------------------------|
| `target\debug\vitral.exe` | `<id>` |
| `Apps\<copie-locale>\2930a92\release\vitral.exe` | `<id>` |
| `Apps\<copie-locale>\2930a92-dossiers\release\vitral.exe` | `<id>` |
| `<cache-local>\…\cargo-target\release\vitral.exe` | `<id>` |

**Méthode** (piste A du plan, appliquée aux copies mortes) :

1. Relire le registre (les chemins / clés peuvent avoir bougé). Confirmer le `vitral.exe` **publié** encore vivant.
2. Quitter Vitral.
3. Optionnel : archiver ou supprimer les 4 exe ci-dessus (ils deviennent orphelins).
4. Pour **une** clé non publiée : `reg export` de cette clé seule, puis retrait manuel, relancer l’exe publié, vérifier tray / flyout / menu / play-pause.
5. Répéter. Recette : **une** ligne Vitral dans Autres icônes. Ne pas toucher la clé de l’install publiée.
6. Après publication, ne plus lancer debug / snapshots / sandbox sur cette machine (sinon une nouvelle ligne revient).

**Interdit :** script qui boucle sur toutes les clés Vitral ; GUID « pour voir » ; toucher `config.json` / profils.

## Diagnostic (fait 2026-09-07)

### 1. Comment Windows associe les entrées tray à l’application — **fait**

Cartographier, pour *chaque* ligne « Vitral » visible :

| Signal | Question |
|--------|----------|
| Chemin de l’exécutable | Quel `vitral.exe` (ou cargo target) Windows a enregistré ? |
| Nom d’application | Uniquement `APP_NAME` / tooltip, ou ressource VERSIONINFO / AUMID ? |
| GUID ou identité Shell | `tray-icon` / Shell_NotifyIcon utilise-t-il un GUID ? Si non, la clé est-elle le chemin ? |
| Icône | Hash visuel vs ressource embarquée vs icône extraite du .exe |
| Historique | Builds debug vs release, worktrees, dossiers `target\`, anciennes copies |

Méthode : inspection **non destructive** (faite). Réponses : spec § Constat — Windows clé par **chemin d’exe** ; pas de GUID/AUMID ; `IconName` vide.

### 2. Origine des doublons — **fait** (5 chemins distincts, tous sur disque)

Vérifier, dans cet ordre, si les quatre lignes extra viennent de :

- anciennes installations (copie manuelle, autre dossier utilisateur) ;
- **changement de chemin** de l’exécutable (déplacement, rebuild `target\debug` vs `target\release`) ;
- instances de **worktrees** / checkouts parallèles (`vitral-ui-*`, etc.) ;
- identifiants d’icône différents (tooltip, icône play vs pause, recréation du `TrayIcon`) ;
- enregistrements Windows persistants qui survivent à la disparition du .exe.

Réponse : pas un bug Vitral. Cinq chemins distincts encore sur disque (release, debug, deux copies `Apps\<copie-locale>`, sandbox Cursor). Aucun worktree `vitral-ui-*`.

### 3. Stratégie — **tranchée**

- Sprint : piste B (multi-chemins dev) — pas de code, pas de GUID.
- Publication : nettoyage contrôlé des 4 chemins non publiés (section ci-dessus).
- Installateur / AUMID : seulement si l’exe publié **change encore de dossier** après v0.16.0.

### 4. Conservations obligatoires

Toute solution future doit laisser intact :

- la garde **mono-instance** ;
- l’**icône tray** active (play / pause) ;
- le **menu clic droit** ;
- le **flyout clic gauche** ;
- le comportement **après mise à jour** (une entrée, pas une nouvelle ligne à chaque version si le chemin d’install est stable).

Les préférences Vitral (config, profils, thèmes) ne doivent pas être touchées par un nettoyage d’entrées Windows.

## Critère d’acceptation (publication)

- Dans **Autres icônes**, une seule ligne **Vitral** pour l’exe publié.
- Les 4 chemins du tableau « Retirer » sont partis (ou re-constatés orphelins inoffensifs si Windows refuse le retrait).
- Tray / flyout / rotation / mono-instance / préférences inchangés.

## Hors fiche

- Patch tray / flyout / menu / rotation.
- Suppression « pour voir » des interrupteurs **pendant le sprint**.
- GUID dans `TrayIconBuilder` (le constat l’écarte).

## Relance

À l’ouverture de `docs/RELEASE-0.16.0.md` : section **Nettoyage à la publication** de cette fiche + Constat de la spec. Relire le registre **le jour J** (ne pas faire confiance aux clés de septembre). Puis une clé, une relance.
