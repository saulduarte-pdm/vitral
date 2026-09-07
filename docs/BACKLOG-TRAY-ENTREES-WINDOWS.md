# Backlog — Entrées Vitral dupliquées dans Windows

**Statut :** ouvert, priorité basse, hors sprint courant.  
**Date d’observation :** 2026-09-03.  
**Spec d’implémentation :** [`specs/2026-09-07-tray-entrees-windows.md`](specs/2026-09-07-tray-entrees-windows.md) — lot 1 = diagnostic lecture seule.  
**Périmètre :** *ne pas coder tant que le chantier n’est pas ouvert.* Cette fiche documente le constat. Elle n’autorise ni correctif tray, ni nettoyage registre, ni changement d’installateur.

## Observation

Dans Windows 11 :

**Paramètres → Personnalisation → Barre des tâches → Autres icônes de barre d'état système**

cinq lignes portent le nom **Vitral**. Une seule correspond à l’installation fonctionnelle actuelle. Les quatre autres semblent des traces d’anciennes installations, d’exécutables déplacés, ou de builds de développement.

Capture : liste Windows des icônes système (cinq libellés identiques « Vitral », icônes et interrupteur Afficher/Masquer par ligne).

## Classement

- Priorité : **basse** / backlog futur.
- **Hors périmètre** du correctif visuel tray / flyout / rotation en cours.
- Ne pas supprimer les entrées manuellement tant que leur origine n’est pas identifiée.
- Ne pas modifier maintenant :
  - le tray riche ;
  - le flyout (clic gauche) ;
  - le menu contextuel (clic droit) ;
  - la logique de rotation ;
  - l’installation ou le démarrage.

## Contexte code (état au 2026-09-03, lecture seule)

Points d’ancrage utiles *quand* le chantier sera ouvert — pas des cibles de patch aujourd’hui :

- Identité affichée : constante `APP_NAME = "Vitral"` (`src/main.rs`).
- Construction de l’icône tray : `TrayIconBuilder::new()` sans identifiant Windows explicite (pas de GUID Shell posé dans Vitral). Tooltip `"Vitral - …"`, icône RGBA 32×32, menu droit, clic gauche sans menu (`src/tray/construction.rs`).
- Icônes play/pause : `src/tray/icones.rs`.
- Fenêtre native `eframe::run_native(APP_NAME, …)` (`src/main.rs`).
- Garde **mono-instance** : `src/app_interface.rs` (commentaire et champ `instance`). Une seule instance *vivante* n’empêche pas Windows de *retenir* d’anciennes identités tray.

Windows associe en général une ligne « Autres icônes » à une **identité persistante** (chemin d’exécutable, parfois AppUserModelID / GUID d’icône de notification), pas seulement au nom « Vitral ». Plusieurs chemins = plusieurs lignes, même si le binaire s’appelle encore Vitral.

## À investiguer ultérieurement

### 1. Comment Windows associe les entrées tray à l’application

Cartographier, pour *chaque* ligne « Vitral » visible :

| Signal | Question |
|--------|----------|
| Chemin de l’exécutable | Quel `vitral.exe` (ou cargo target) Windows a enregistré ? |
| Nom d’application | Uniquement `APP_NAME` / tooltip, ou ressource VERSIONINFO / AUMID ? |
| GUID ou identité Shell | `tray-icon` / Shell_NotifyIcon utilise-t-il un GUID ? Si non, la clé est-elle le chemin ? |
| Icône | Hash visuel vs ressource embarquée vs icône extraite du .exe |
| Historique | Builds debug vs release, worktrees, dossiers `target\`, anciennes copies |

Méthode : inspection **non destructive** (lecture registre / Explorer des propriétés, pas de suppression). Documenter les clés trouvées avant toute écriture.

### 2. Origine probable des doublons

Vérifier, dans cet ordre, si les quatre lignes extra viennent de :

- anciennes installations (copie manuelle, autre dossier utilisateur) ;
- **changement de chemin** de l’exécutable (déplacement, rebuild `target\debug` vs `target\release`) ;
- instances de **worktrees** / checkouts parallèles (`vitral-ui-*`, etc.) ;
- identifiants d’icône différents (tooltip, icône play vs pause, recréation du `TrayIcon`) ;
- enregistrements Windows persistants qui survivent à la disparition du .exe.

Ne pas conclure « bug Vitral » tant que plusieurs chemins d’exe n’ont pas été exclus.

### 3. Stratégie propre (après identification)

Objectif produit : **une seule entrée** correspondant à l’installation active.

Pistes à départager *après* le diagnostic, jamais en premier :

- désinstallation / nettoyage **contrôlé** des anciennes identités (une par une, avec sauvegarde) ;
- stabilité du chemin et de l’identité de l’exécutable (emplacement d’install fixe) ;
- éventuel installateur (raccourci, AUMID unique, désinstalleur qui retire l’entrée tray) ;
- éventuellement un GUID d’icône de notification **stable** — seulement si le diagnostic le justifie.

**Interdit sans sauvegarde et sans preuve d’origine :** suppression destructive du registre (`NotifyIconSettings`, etc.).

### 4. Conservations obligatoires

Toute solution future doit laisser intact :

- la garde **mono-instance** ;
- l’**icône tray** active (play / pause) ;
- le **menu clic droit** ;
- le **flyout clic gauche** ;
- le comportement **après mise à jour** (une entrée, pas une nouvelle ligne à chaque version si le chemin d’install est stable).

Les préférences Vitral (config, profils, thèmes) ne doivent pas être touchées par un nettoyage d’entrées Windows.

## Critère d’acceptation (futur)

- Dans **Autres icônes de barre d'état système**, une seule ligne **Vitral** correspond à l’installation active.
- Les anciennes lignes sont **identifiées** (chemin / identité) puis nettoyées, ou documentées comme orphelines inoffensives si Windows ne permet pas un retrait sûr.
- Aucune régression tray / flyout / rotation / mono-instance / préférences.

## Hors fiche

- Correctif visuel tray en cours.
- Suppression manuelle « pour voir » des quatre interrupteurs.
- Chantier installateur tant que le diagnostic chemin/identité n’est pas écrit.

## Relance

Quand ce backlog passe en chantier : suivre [`specs/2026-09-07-tray-entrees-windows.md`](specs/2026-09-07-tray-entrees-windows.md). Relire `src/tray/construction.rs` et la garde dans `src/app_interface.rs`, puis un diagnostic lecture-seule des identités Windows *avant* tout patch.
