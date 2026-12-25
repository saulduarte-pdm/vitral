# PLAN-A1.md — Plan d’implémentation de la piste A1

Sources : `docs/DESIGN.md` (constat live, 87 fonctions) ; `SYNTHÈSE-DESIGN.md` (plan P0/P1/P2, specs consolidées, arbitrages C1–C9).
Règle produit : **100 % des 87 fonctions conservées** (live, orphelines, config-seules). Aucune fonctionnalité nouvelle hors le périmètre A1 déjà tranché. Zéro code dans ce document.

---

## 0. Principes

- **Ordre de livraison** : tout P0 avant tout P1 ; tout P1 avant tout P2. Un lot P1 ne démarre pas tant que les P0 dont il dépend ne sont pas recettés. Les P2 restent optionnels et hors engagement du premier chantier.
- **Règle de lot** : un lot = un thème cohérent, démontrable seul, **réversible** (un revert de commit rétablit l’état précédent sans laisser de surface à moitié branchée). Chaque lot traverse le minimum de couches nécessaires, mais livre un chemin utilisateur testable de bout en bout.
- **Découpage par couche** (à indiquer dans chaque lot) :
  - **frontend** — UI egui (compact, étendu, Paramètres, revue, widgets, jetons visuels) ;
  - **backend** — logique, `config.json` / `state.json`, tray Win32, hotkeys, `interface.status`, mpv/diagnostic ;
  - **doc** — README, CHANGELOG `[Non publié]`, éventuellement note de recette. Pas de maquettes, pas de zip, pas de binaires.
- **Contraintes MAO non négociables** (régression = échec du lot) : Windows 11 native ; pas d’entrée barre des tâches / Alt-Tab ; X et réduire = masquer (rotation continue) ; tray restaurateur ou plat selon le lot, jamais un second processus ; zéro décodage d’image en RAM ; disque silencieux (pas de watcher, persist uniquement sur action utilisateur).
- **i18n** : toute **nouvelle** clé est prévue dans les 6 langues (FR · EN · PT · ES · HI · ZH). Ce plan ne liste que les **noms de clés**. Les clés déjà écrites et orphelines sont réutilisées, pas recréées.
- **Arbitrages déjà tranchés** (ne pas reouvrir dans un lot) : C1 panneau `revue.rs` ; C2 tray restaure le dernier mode ; C3 pas de corbeille dans les puits en A1 ; C4 six onglets Paramètres en fin de P1 ; C5 ComboBox texte pour la langue ; C6 exposer 71/72/81/82, laisser 73/74 en config documentée ; C7 tray plat conservé ; C8 pas de bouton « Réinitialiser les raccourcis » ; C9 piste B hors A1.

---

## 1. Lots P0 (indispensables)

### P0-1 — Statut vivant

- **Nom du lot** : Statut vivant (lecture de `interface.status`).
- **Couches** : frontend (bande message compact + étendu) ; backend (contrat de sévérité / durée de vie du message, si le champ actuel est une simple chaîne) ; doc (CHANGELOG).
- **Objectif utilisateur** : quand l’app a quelque chose à dire (scan, cycle épuisé, erreur, mpv, « aucun fond précédent »), l’utilisateur le lit à l’écran au lieu de deviner.
- **Périmètre** :
  - **Change** : une ligne sous la bande statut en compact et en étendu ; témoin 7 px (muted = info, ambre = avertissement, oxide_label = erreur) ; texte élidé, tooltip = message complet ; auto-effacement pour les trois sévérités (info 6 s, avertissement 10 s, erreur 15 s ; aucune ne persiste, toute erreur part dans `diagnostic.log`) ; hauteur 0 si vide. Messages déjà écrits ailleurs dans le produit, enfin affichés.
  - **Ne change pas** : les 87 fonctions ; les écritures existantes dans `interface.status` (scan, bans, cycle, corbeille, démarrage auto, lots, recycle, précédent) ; Paramètres (ligne de pied **optionnelle**, hors premier lot) ; tray tooltip ; pas de toasts Windows ; pas d’écran Logs.
- **Dépendances** : aucune — démarrable immédiatement. Préalable de P0-5, P1-4 (messages d’aide), P1-5.
- **Fichiers / modules impactés** :
  - `src/ui_bas/compact.rs` (bande statut / insertion de la ligne)
  - `src/ui_bas/etendu.rs` (idem, panneau central)
  - `src/ds/widgets.rs`, `src/ds/regie.rs` (bande, témoin 7 px, élision)
  - `src/app_interface.rs` (champ `status` ; éventuel contrat sévérité / horodatage)
  - `src/main.rs` (écritures scan / persist déjà présentes — à classer, pas à inventer)
  - `src/app_media/lot.rs`, `src/app_media/actions.rs` (lots, précédent, recycle, ban)
  - `src/ui.rs` (reset cycle, tout retirer, démarrage auto)
  - `src/ui_parametres/bannis.rs`, `src/ui_parametres/profils.rs` (erreurs / « dernier profil »)
  - `src/i18n/mod.rs`, `src/i18n/fr.rs`, `src/i18n/en.rs`, `src/i18n/pt.rs`, `src/i18n/es.rs`, `src/i18n/hi.rs`, `src/i18n/zh.rs`
  - `CHANGELOG.md`
- **Risques techniques identifiés** :
  - `interface.status` est aujourd’hui une chaîne sans sévérité ni TTL : l’auto-effacement et le témoin ambre/erreur exigent un **contrat** (sinon tout disparaît, y compris « mpv introuvable »).
  - Hauteur compact ancrée bas-droite : une ligne qui apparaît/disparaît **déplace** la fenêtre vers le haut ; à vérifier avec l’ancrage tray et le pin écran (`src/window.rs`, `src/app_update/mise_en_page.rs`).
  - Messages déjà i18n vs `format!` bruts : ne pas casser les 6 langues sur les messages composés.
- **Critères d’acceptation** :
  1. Avec au moins un dossier, clic Rafraîchir : « Analyse des dossiers… » (ou équivalent i18n) est **visible** sous la bande statut, puis disparaît une fois le scan terminé.
  2. Forcer un « Fond précédent » sans lot précédent : le message déjà écrit (« Aucun fond précédent ») est **lu** à l’écran (compact et étendu).
  3. Ligne vide : aucun bandeau fantôme (hauteur 0) ; la bande statut historique (EN LECTURE / EN PAUSE / À L’ARRÊT) reste inchangée.
  4. Un message long est élidé ; le survol affiche le texte complet.
  5. Thème Clair (Papier) et Sombre (Graphite) : témoin et texte lisibles (contraste visuel manuel).
  6. X / réduire masque toujours la fenêtre ; la rotation continue ; pas d’entrée Alt-Tab.
- **Traductions nécessaires** : `StatusLigne` (clé conteneur / accessibilité de la bande) — ×6. Les messages métier existants (`StatutScanEnCours`, `StatutCycleReinitialise`, etc.) sont **réutilisés**, pas recréés.

---

### P0-2 — Revue rebranchée

- **Nom du lot** : Revue rebranchée (fonctions 51–54, panneau existant).
- **Couches** : frontend (`revue.rs` monté sur le chemin live) ; backend (`ReviewState` déjà posé par les hotkeys, élargissement fenêtre) ; doc (CHANGELOG ; README si les hotkeys « Revoir » y sont décrites comme cassées ou absentes).
- **Objectif utilisateur** : Win+Maj+V et Win+Maj+B montrent réellement les lots en cours / précédents, avec les mêmes gestes que les puits (dont seek −10).
- **Périmètre** :
  - **Change** : appeler le panneau `revue.rs` depuis le chemin de rendu live (`ui_panneau_bas` / `mise_en_page`) ; insertion compact = entre transport et puits ; étendu = au-dessus des puits ; ajout seek **−10** pour parité puits (écart DESIGN.md §3.54) ; Fermer la revue ou Échap restaure la vue ; **plus aucun élargissement de fenêtre sans contenu dessiné**.
  - **Ne change pas** : les 6 hotkeys restent 6 (pas de 7ᵉ) ; pas de puces EN COURS / PRÉCÉDENTES dans la table (P2, C1 bis) ; pas de corbeille dans les puits (C3) ; capture des raccourcis dans Paramètres (libellés déjà là) ; tray plat (pas d’item « Revoir » — C7).
- **Dépendances** : aucune bloquante. Recette plus nette si P0-1 est déjà là (messages d’erreur revue / précédent). Peut se faire en parallèle de P0-3 / P0-4.
- **Fichiers / modules impactés** :
  - `src/ui_bas/revue.rs` (montage, seek −10, plus `dead_code`)
  - `src/ui_bas/mod.rs`, `src/ui_bas/compact.rs`, `src/ui_bas/etendu.rs`
  - `src/app_review.rs` (`ReviewState`, dims, `review_needed_w`)
  - `src/app_update/mise_en_page.rs` (largeur conditionnelle si `review.is_some()`)
  - `src/hotkeys.rs`, `src/main.rs` (handle_hotkey V/B — déjà posent l’état)
  - `src/ui_parametres/raccourcis.rs` (les deux lignes cessent d’être des mensonges ; pas de nouveau contrôle)
  - `src/i18n/mod.rs` + les 6 fichiers langue
  - `CHANGELOG.md`
- **Risques techniques identifiés** :
  - **[À CONFIRMER] DESIGN.md §13.5** : `review.is_some()` élargit déjà la fenêtre compacte **sans** dessiner la revue. Rebrancher **et** empêcher l’élargissement fantôme est le cœur du lot ; un oubli laisse une console 480 qui « saute » en largeur.
  - Parité seek −10 : la revue n’a historiquement pas −10 ; les puits oui. Grisage début/fin et durée Shell inconnue **[INCONNU]** (README) — même règle que les puits, pas une règle nouvelle.
  - Compact 480 + panneau revue + puits : hauteur vers le haut (ancrage BR). Pin écran vs tray (§11-20) : la revue ne doit pas casser le clamp zone de travail.
  - Modules encore dead à côté (`pied.rs`, `prolonger.rs`, `ui_central.rs`) : ne pas les « réactiver » par confusion.
- **Critères d’acceptation** :
  1. Rotation en cours, fenêtre compacte : Win+Maj+V affiche le panneau « Images en cours : » en moins d’une seconde, avec une rangée par écran actif.
  2. Win+Maj+B affiche « Images précédentes : » si un lot précédent existe ; sinon l’utilisateur **voit** un retour (via P0-1 si déjà livré, ou état vide du panneau) — plus de silence total.
  3. Sur une vidéo du panneau : les quatre seeks −10 / −1 / +1 / +10 sont présents et se comportent comme sur le puits du même écran.
  4. Ouvrir / Bannir / Corbeille du panneau fonctionnent comme documenté dans DESIGN.md §3.54 / §6 (Corbeille = Explorateur, réversible OS).
  5. « Fermer la revue » et Échap ferment le panneau ; la largeur revient au mode compact 480 ou étendu 760 **sans** rester élargie à vide.
  6. Les quatre autres hotkeys (N, P, Espace, W) restent opérationnelles fenêtre visible **et** masquée.
- **Traductions nécessaires** : `SeekMoinsDixRevue` — ×6. Réemploi : `TitreImagesEnCours`, `TitreImagesPrecedentes`, `BtnFermerRevue`, `LabelMoins10m`, actions Ouvrir / Bannir / Corbeille déjà traduites.

---

### P0-3 — Tray restaurateur

- **Nom du lot** : Tray restaurateur (dernier mode, plus de force-compact).
- **Couches** : backend (`show_from_tray`, mémorisation du mode) ; frontend (aucun widget nouveau ; tests de contrat UI) ; doc (README : ouvrir depuis le tray ne « ramène » plus au compact).
- **Objectif utilisateur** : double-clic tray, item d’ouverture et Win+Maj+W ramènent **là où on était** (compact, étendu, ou Paramètres avec son onglet), au lieu d’écraser le travail.
- **Périmètre** :
  - **Change** : `show_from_tray` restaure le dernier mode connu ; cas « jamais ouverte / premier réveil » → compact (comportement actuel conservé) ; item tray d’ouverture relibellé « Afficher » si on touche le wording (clé dédiée).
  - **Ne change pas** : menu tray **plat** (C7) ; X = masquer ; pas d’Alt-Tab ; `with_menu_on_left_click(false)` (clic gauche icône toujours inerte — Flyout = P2/B) ; sous-menu Profils ; Écran noir / Quitter ; hotkeys N/P/Espace ; `start_expanded` (prochain lancement seulement, fonction 30).
- **Dépendances** : aucune. Recette revue (P0-2) : si la revue était ouverte au masquage, décider **explicitement** de restaurer aussi `review` ou de la fermer — recommandation de ce plan : **restaurer le mode fenêtre** (compact/étendu/Paramètres), fermer la revue au masquage si elle complique le restore (réversible). Trancher dans la recette du lot, pas en P2.
- **Fichiers / modules impactés** :
  - `src/main.rs` (`show_from_tray`, `handle_hotkey` W)
  - `src/app_update/tray.rs` (`dispatcher_tray` → Show)
  - `src/app_update/fenetre.rs` (`reveil_instance` 2ᵉ lancement)
  - `src/app_update/mod.rs` (test actuel `show_from_tray_ouvre_le_mode_compact` — **contrat à inverser**)
  - `src/app_interface.rs` (champs `hidden`, `show_settings`, `wants_tray_anchor` ; mémorisation mode)
  - `src/config.rs` (`compact` persisté — ne pas s’en servir comme unique mémoire si Paramètres est session-only)
  - `src/tray/construction.rs`, `src/tray/etat.rs`, `src/tray/evenements.rs`
  - `src/i18n/*` (libellé item)
  - `README.md`, `CHANGELOG.md`
- **Risques techniques identifiés** :
  - `show_settings` n’est **pas** persisté : la mémoire du « dernier mode » doit vivre en session (et éventuellement survivre au hide hors écran, pas forcément à un kill processus). Documenter : après relance exe, défaut compact / `start_expanded` inchangé.
  - Test unitaire actuel **affirme** le force-compact : le lot échoue la CI s’il n’est pas mis à jour — ce n’est pas une option.
  - Réveil 2ᵉ instance (`src/instance.rs` + `fenetre.rs`) doit suivre **la même** règle que le double-clic, sinon deux comportements.
  - Ancrage tray vs pin écran N (§11-20) : restaurer Paramètres 760 ne doit pas ignorer `ecran_fenetre`.
- **Critères d’acceptation** :
  1. Ouvrir Paramètres (n’importe quel onglet), masquer (X), double-clic tray → Paramètres **rouverts sur le même onglet**, pas le compact.
  2. Vue étendue, masquer, item tray d’ouverture → étendu, historique visible.
  3. Daily : rester en compact, masquer, double-clic → compact (aucune différence perçue).
  4. Premier affichage de la session (lancement `--tray` puis double-clic) → compact, comme aujourd’hui.
  5. Win+Maj+W depuis une autre app (DAW) : même règle de restauration ; toujours pas d’entrée Alt-Tab.
  6. Changement de profil depuis le tray pendant la fenêtre masquée : au réveil, le mode fenêtre restauré, profil actif à jour.
- **Traductions nécessaires** : `TrayAfficher` — ×6. Réemploi possible de `TrayOuvrirFenetre` **si** la sémantique est strictement « afficher la fenêtre » ; sinon nouvelle clé et ancienne laissée orpheline jusqu’au ménage P2 doc.

---

### P0-4 — Langue exposée

- **Nom du lot** : Langue exposée (fonction 70, ComboBox texte).
- **Couches** : frontend (bande LANGUE dans Général) ; backend (persist `config.language`, `sync_langue` tray déjà écrit) ; doc (README : plus besoin d’éditer le JSON).
- **Objectif utilisateur** : changer de langue dans Paramètres, en 3 clics, sans fermer l’app ni éditer `config.json`.
- **Périmètre** :
  - **Change** : bande LANGUE entre THÈME et PROFIL ; ComboBox texte endonymes (Français, English, Português, Español, हिन्दी, 中文) — arbitrage C5 ; persist immédiat ; repeint UI + retexte tray (mécanique `src/app_update/tray.rs` `sync_langue` déjà là).
  - **Ne change pas** : les 6 catalogues de traductions ; pas de sélecteur drapeau live (textures stitch restent inutilisées) ; `ui_selecteur_langue` dans `src/ui.rs` n’est **pas** réactivé tel quel (popup drapeaux = ancien chemin dead) ; pas de bande langue dans compact/étendu/tray ; hors_cloud et autres config-seules (P1-2).
- **Dépendances** : aucune. Idéal après P0-3 pour recetter « changer la langue **dans** Paramètres, masquer, double-clic → Paramètres encore là, tray déjà retexté ».
- **Fichiers / modules impactés** :
  - `src/ui_parametres/mod.rs` (ordre des bandes Général, enum onglets inchangé)
  - `src/ui_parametres/theme.rs` (voisinage THÈME) — ou nouveau module bande langue collé à Général, sans nouveau fichier imposé
  - `src/ui.rs` (`ui_selecteur_langue` : **ne pas** brancher le popup drapeaux ; ComboBox à poser côté Paramètres)
  - `src/ui_central.rs` (dead — ne pas rebrancher le panneau central pour « récupérer » les drapeaux)
  - `src/config.rs` (`language`)
  - `src/app_update/tray.rs` (`sync_langue`)
  - `src/ds/mod.rs` / install fonts (Nirmala / YaHei au changement HI/ZH — déjà dans le sélecteur dead)
  - `src/i18n/mod.rs` + 6 langues (bande « LANGUE » orpheline à poser)
  - `README.md`, `CHANGELOG.md`
- **Risques techniques identifiés** :
  - Le sélecteur drapeaux **existe** et tentera d’être recollé : le lot **interdit** ce contrôle (C5). Recette = ComboBox, pas drapeaux.
  - Changement HI/ZH : fontes disque `C:\Windows\Fonts\` **[À CONFIRMER]** si absentes (DESIGN.md §13.7 Bahnschrift analogue). Repli lisible obligatoire (codes langue, pas boutons vides).
  - ComboBox egui + endonymes non latins : largeur bande Général 760, pas de coupe « F / R » comme l’ancien popup.
- **Critères d’acceptation** :
  1. Paramètres → Général : bande LANGUE visible **sans scroll excessif** (au-dessus de PROFIL).
  2. Les 6 langues sont choisibles ; au changement, libellés UI **et** menu tray sont dans la nouvelle langue à la frame suivante (ouvrir le clic droit tray pour vérifier).
  3. Relancer l’app : la langue persistée est celle choisie (pas un retour à la locale Windows).
  4. Aucun drapeau n’est requis pour identifier la langue.
  5. Thème clair et sombre : ComboBox lisible.
  6. Les 6 hotkeys et le masquage X restent indépendants de la langue.
- **Traductions nécessaires** : **aucune nouvelle clé de valeur** (endonymes = données de `Lang`, bande LANGUE déjà prévue i18n). Si la clé de bande n’a pas de nom stable dans `TrKey`, réutiliser la clé orpheline existante (ex. titre de bande langue déjà dans les catalogues). Pas de `StatusLigne` ici.

---

### P0-5 — Cycle épuisé : message + reset en compact

- **Nom du lot** : Cycle épuisé visible et relançable en 480.
- **Couches** : frontend (action inline dans la bande message compact, ou chip cycle si saturation) ; backend (même action que fonction 23 `action_reset_cycle`) ; doc (CHANGELOG).
- **Objectif utilisateur** : quand toutes les images ont été vues, le Daily en compact **comprend** pourquoi ça s’est arrêté et peut recommencer le cycle en un clic, sans passer par l’étendu.
- **Périmètre** :
  - **Change** : le message existant « Toutes les images ont été vues » (ou équivalent i18n déjà écrit) passe par le statut vivant **ambre** ; bouton inline « Recommencer le cycle » à côté du message (même sémantique que « Réinitialiser le cycle », fonction 23) ; seen vidé, rotation peut repartir.
  - **Ne change pas** : bouton « Réinitialiser le cycle » du pied **étendu** (il reste) ; Recommencer **par dossier** (fonction 22) ; recyclage automatique d’images (fonction 13) — le message de recyclage sera lu grâce à P0-1, pas réécrit ici ; tray ; Paramètres.
  - **Variante de repli** (spécifiée, pas une feature nouvelle) : si la bande message sature (beaucoup d’écrans), chip `vues/total` cliquable au pied compact — même action 23. Une seule des deux formes livrée, pas les deux.
- **Dépendances** : **P0-1 obligatoire** (sans ligne de statut, le message reste muet). P0-2/3/4 non requis.
- **Fichiers / modules impactés** :
  - `src/ui_bas/compact.rs` (bande message + bouton / chip)
  - `src/ui.rs` (`action_reset_cycle`)
  - `src/app_media/lot.rs`, `src/main.rs` (`appliquer_refresh` / `rotation_status`)
  - `src/ui_bas/etendu.rs` (vérifier non-régression du bouton pied)
  - `src/i18n/*`
  - `CHANGELOG.md`
- **Risques techniques identifiés** :
  - Confusion **recyclage** (fonction 13, rotation continue) vs **arrêt épuisé** (README : la rotation s’arrête). Le témoin ambre + CTA ne doivent apparaître que dans le cas « arrêté faute de stock », pas à chaque image recyclée.
  - Double CTA : inline compact + « Réinitialiser le cycle » étendu = **même** effet (seen + refresh), pas deux sémantiques.
  - Compact ancré BR : le bouton inline augmente la largeur utile de la ligne de statut (480).
- **Critères d’acceptation** :
  1. Playlist volontairement minuscule, tout voir : en compact, message ambre visible + action « Recommencer le cycle ».
  2. Clic : compteurs vues à 0 (ou équivalent visible), Démarrer / lecture possible à nouveau.
  3. En étendu, « Réinitialiser le cycle » fait **strictement** la même chose.
  4. X masque ; pas de quitter ; disque : pas de rescan continu (un refresh sur action, comme aujourd’hui).
  5. Aucun écran noir inexpliqué au moment de l’épuisement : soit fonds posés restants, soit message qui l’explique (constat DESIGN : fonds restent jusqu’à autre action).
- **Traductions nécessaires** : `BtnRecommencerCycleInline` — ×6. Message d’épuisement : clé existante réutilisée (ne pas dupliquer).

---

## 2. Lots P1 (ensuite)

### P1-1 — Onglet Raccourcis

- **Nom du lot** : Onglet Raccourcis (idée 6, spec 2026-08-29 lot 3).
- **Couches** : frontend (piste onglets + déplacement de bande) ; backend (aucun changement de capture / `hotkeys`) ; doc (CHANGELOG).
- **Objectif utilisateur** : capturer un raccourci en allant directement sur une puce, sans scroller tout Général (thème, jetons, profil, système, écrans).
- **Périmètre** :
  - **Change** : 5ᵉ puce **Raccourcis** ; les 6 lignes (libellé, combo, Définir la touche) déménagent telles quelles ; Général raccourcit.
  - **Ne change pas** : frappe réelle, Échap annule, conflit rouge, pas de cases modificateur, **pas** de bouton Réinitialiser (C8) ; les 6 actions restent les 6 de DESIGN.md §9 ; Win via `GetAsyncKeyState` inchangé.
- **Dépendances** : tous les P0 recettés (P0-2 a rendu les lignes Revoir non mensongères — l’onglet ne doit pas relivrer une revue fantôme). P1-2 n’est pas requis (état intermédiaire = 5 onglets, puis 6).
- **Fichiers / modules impactés** :
  - `src/ui_parametres/mod.rs` (`OngletParametres`, piste, tests `libelles_onglets_distincts_dans_chaque_langue`)
  - `src/ui_parametres/raccourcis.rs` (contenu inchangé, parent changé)
  - `src/hotkeys.rs` (pas de logique nouvelle — recette de non-régression)
  - `src/i18n/*`
  - `CHANGELOG.md`
- **Risques techniques identifiés** :
  - Largeurs mesurées / boutons alignés de la bande actuelle : un changement de largeur utile d’onglet (moins de scroll Général) peut casser l’alignement « Définir la touche ».
  - Tests i18n : chaque langue doit avoir 5 (puis 6) libellés d’onglets **distincts**.
- **Critères d’acceptation** :
  1. Piste : Général · Dossiers · Favoris · Bannis · Raccourcis (Avancé absent tant que P1-2 n’est pas livré).
  2. Depuis compact : engrenage → puce Raccourcis → les 6 lignes visibles **sans** scroller Général.
  3. Capture : Définir → combo réelle → enregistré ; Échap n’écrit pas ; conflit = texte rouge + « (déjà utilisé) ».
  4. Les 6 hotkeys fonctionnent encore fenêtre masquée (DAW au premier plan).
  5. Général ne contient plus la bande RACCOURCIS GLOBAUX.
- **Traductions nécessaires** : `OngletRaccourcis` — ×6. Réemploi `TitreRaccourcis`, `BtnDefinirTouche`, `StatutAppuieTouche`, `SuffixeDejaUtilise`.

---

### P1-2 — Onglet Avancé

- **Nom du lot** : Onglet Avancé (fonctions 71, 72, 81, 82).
- **Couches** : frontend (6ᵉ puce + bandes) ; backend (cases déjà persistées, chemin diagnostic, lecture intégrité mpv) ; doc (README : 73/74 restent JSON, décision C6 **écrite**).
- **Objectif utilisateur** : régler hors-cloud et historique mémoire, voir l’intégrité mpv et ouvrir `diagnostic.log`, sans éditer les JSON.
- **Périmètre** :
  - **Change** : onglet Avancé ; bandes SYNCHRONISATION (case `hors_cloud`, 71) ; HISTORIQUE (case mémoire seule, 72, **confirmation in-place**, clés orphelines) ; VIDÉO (bandeau intégrité mpv, 82, lecture seule, 4 états + « pas encore vérifié », **non bloquant**) ; DIAGNOSTIC (chemin du log **[À CONFIRMER chemin exact `diag::init`]** + bouton Ouvrir, 81).
  - **Ne change pas** : fonctions 73 (couleurs de bandes) et 74 (intervalles de session) — **pas d’UI**, config documentée (C6) ; vidéo toujours lancée si SHA non conforme ; pas d’écran Logs in-app ; pas d’undo in-app.
- **Dépendances** : **P1-1** (la piste passe de 5 à 6 puces de façon ordonnée). P0-1 utile pour les confirmations / erreurs affichées. P1-5 complète le bandeau au moment de l’échec runtime.
- **Fichiers / modules impactés** :
  - `src/ui_parametres/mod.rs` (enum, piste 6 puces)
  - nouveau contenu Avancé sous `src/ui_parametres/` (module dédié ou bandes dans `mod.rs` — un seul endroit)
  - `src/ui_parametres/systeme.rs` (ne **pas** rallonger SYSTÈME : les cases 71/72 vont ici, pas dans Général)
  - `src/config.rs` (`hors_cloud`, `historique_memoire`)
  - `src/mpv_integrite.rs`
  - `src/diag.rs`, `src/paths.rs` (emplacement log)
  - `src/historique.rs` / `src/historique_session.rs` (effet mémoire seule)
  - `src/i18n/*`
  - `README.md`, `CHANGELOG.md`
- **Risques techniques identifiés** :
  - **[À CONFIRMER] DESIGN.md §3.81 / §13.3** : chemin `diagnostic.log` (à côté de l’exe vs `%APPDATA%\Vitral\`). Afficher un mauvais chemin = lot raté. Vérifier `diag::init` avant de figer le libellé.
  - Case hors_cloud : attribut dossier AppData — effet **peu visible** ; ne pas promettre un « bouton nuage » Windows.
  - Historique mémoire : confirmation in-place (pas de ContentDialog) ; bascule inverse (réactiver l’écriture disque) sans seconde sémantique cachée.
  - Intégrité mpv : 4 états + « pas encore vérifié » — coller aux clés `TitreIntegriteMpv` déjà écrites, ne pas inventer un 6ᵉ état.
- **Critères d’acceptation** :
  1. Six puces : Général · Dossiers · Favoris · Bannis · Raccourcis · Avancé.
  2. Cocher/décocher hors_cloud persiste et survit au relance (vérifier le JSON ou le comportement d’indexation annoncé dans le README, pas un nouveau mécanisme).
  3. Activer « historique mémoire seule » : confirmation in-place ; lots suivants ne s’écrivent plus dans `state.json` ; désactiver restaure l’écriture.
  4. Bandeau mpv lisible **avant** toute vidéo (état « pas encore vérifié » accepté) ; lancer une vidéo ne quitte pas l’app si SHA KO.
  5. « Ouvrir » le diagnostic ouvre le fichier dans l’éditeur/association Windows ; si le fichier n’existe pas encore, message via statut vivant (P0-1) plutôt que silence.
  6. Aucune puce ni case pour couleurs de bandes (73) ni intervalles de session (74).
- **Traductions nécessaires** : `OngletAvance`, `BandeSynchronisation`, `BandeHistoriqueAvance`, `BandeVideoAvance`, `BandeDiagnostic`, `BtnOuvrirDiagnostic` — ×6. Réemploi : clés hors_cloud, historique mémoire + confirmation, `TitreIntegriteMpv`.

---

### P1-3 — Intervalle en étendu

- **Nom du lot** : Intervalle aussi en vue étendue (fonction 9).
- **Couches** : frontend (pied étendu 3 zones) ; backend (même `interval_secs`, persist immédiat) ; doc (CHANGELOG).
- **Objectif utilisateur** : régler la cadence des lots images sans basculer en compact.
- **Périmètre** :
  - **Change** : pied bas étendu en trois zones : INTERVALLE ± | Réinitialiser le cycle | Quitter. Même contrôle qu’en compact (min 5 s, pas ±20 px différents visuellement du compact).
  - **Ne change pas** : compact (pied actuel conservé) ; vidéos = durée fichier, pas l’intervalle ; fonction 23 déjà au pied étendu ; transport ; table historique.
- **Dépendances** : P0 terminés (surtout P0-5 : deux accès reset cycle, compact et étendu, plus l’intervalle des deux côtés). P1-1/2 non requis.
- **Fichiers / modules impactés** :
  - `src/ui_bas/etendu.rs` (pied 50/50 actuel → 3 zones)
  - `src/ui_bas/compact.rs` (référence visuelle du cadre INTERVALLE — duplication de contrôle, pas un troisième widget)
  - `src/ui_bas/pied.rs` (**dead** — ne pas le réactiver « pour factoriser » sans décision ; factorisation = risque de régression hors lot)
  - `src/config.rs` (`interval_secs`)
  - `CHANGELOG.md`
- **Risques techniques identifiés** :
  - Pied 760 : trois zones vs deux aujourd’hui (reset | quitter). Quitter oxide_label et reset weak doivent rester **lisibles** et cliquables (pas d’intervalle qui mange Quitter).
  - `pied.rs` dead vs `bande_pied` compact : deux implémentations ; ce lot **duplique** le contrôle intervalle, il ne fusionne pas les pieds.
- **Critères d’acceptation** :
  1. Vue étendue, pied : INTERVALLE visible, ± change `N s`, persist (relance : même valeur).
  2. Compact : le même intervalle s’affiche (une seule donnée).
  3. Réinitialiser le cycle et Quitter toujours présents et distincts (Quitter = quitter l’app, X = masquer).
  4. Min 5 s respecté (bouton − inerte ou borné).
  5. Rotation images : le nouveau délai s’applique au tick suivant, sans activité disque entre les ticks.
- **Traductions nécessaires** : aucune (`TitreIntervalle`, `LabelSecondes`, `BtnReinitialiserCycle`, `BtnQuitter` existantes).

---

### P1-4 — État vide complété

- **Nom du lot** : État vide (0 dossier) : pied complet + aide masquer + deep-link Dossiers.
- **Couches** : frontend (`pied_vide` compact) ; backend (ouvrir Paramètres **sur l’onglet Dossiers**) ; doc (CHANGELOG).
- **Objectif utilisateur** : dès le premier lancement, pouvoir ouvrir l’étendu, régler l’intervalle, comprendre que X ne quitte pas, et atterrir sur Dossiers depuis le bouton Paramètres.
- **Périmètre** :
  - **Change** : pied vide = INTERVALLE ± + Vue étendue + engrenage (plus seulement « transport indisponible » + engrenage) ; paragraphe : X masque, Quitter vit dans le tray ; bouton Paramètres de l’état vide **ouvre l’onglet Dossiers** (deep-link).
  - **Ne change pas** : CTA « Ajouter un dossier » oxide ; transport **reste** absent tant que folders vide (pas de Démarrer fantôme) ; tray plat ; fonction 14 inchangée.
- **Dépendances** : P0-3 (show_from_tray ne doit pas détruire Paramètres Dossiers pendant l’onboarding). P1-1 utile (onglets stables) mais pas bloquant. P1-6 relibellera éventuellement le paragraphe — livrer ici les **clés** d’aide, P1-6 n’y touche que si le dictionnaire l’exige.
- **Fichiers / modules impactés** :
  - `src/ui_bas/compact.rs` (état vide, pied vide)
  - `src/ui_parametres/mod.rs` (onglet initial / deep-link)
  - `src/app_interface.rs` (`show_settings`, onglet courant)
  - `src/i18n/*`
  - `CHANGELOG.md`
- **Risques techniques identifiés** :
  - Deep-link vs défaut Général : ouvrir l’engrenage **depuis une session avec dossiers** doit rester sur le dernier onglet / Général, pas forcer Dossiers. Seul le CTA Paramètres de **l’état vide** deep-link.
  - Intervalle réglable à vide : persist OK ; Démarrer reste impossible jusqu’à une source (`bascule_disponible`).
  - Vue étendue à 0 dossier : table historique vide + transport indisponible — acceptable ; ne pas réintroduire la liste dossiers dans l’étendu (spec 2026-08-29).
- **Critères d’acceptation** :
  1. Premier lancement (folders vide) : pied = intervalle + Vue étendue + engrenage.
  2. Vue étendue cliquable ; retour compact possible.
  3. Le texte explique que X masque et que Quitter est dans le tray.
  4. Bouton Paramètres de cet écran ouvre **Dossiers** (dialogue Ajouter accessible sans changer d’onglet).
  5. Engrenage du pied, une fois des dossiers ajoutés, n’oblige plus Dossiers (non-régression Général).
- **Traductions nécessaires** : `AideEtatVideMasquer`, `EtatVideIntervalleHint` — ×6.

---

### P1-5 — mpv visible

- **Nom du lot** : Échecs mpv et recyclage lisibles (couplé Avancé).
- **Couches** : frontend (rien de nouveau hors P0-1 / P1-2) ; backend (s’assurer que « mpv.exe introuvable » et recyclage **écrivent** bien `interface.status` avec sévérité persistante) ; doc (README écart « vidéos ignorées »).
- **Objectif utilisateur** : sans `mpv.exe` (ou SHA douteux), comprendre en une session pourquoi les vidéos ne partent pas ; le recyclage d’images n’est plus un mystère.
- **Périmètre** :
  - **Change** : relais **systématique** vers le statut vivant des messages déjà prévus (fonctions 13, 83) ; bandeau Avancé déjà livré en P1-2 = adresse permanente de l’intégrité (82).
  - **Ne change pas** : WorkerW / 24H2 ; lancement vidéo non bloquant ; pas de bandeau dans le compact en plus du statut ; pas de toast OS.
- **Dépendances** : **P0-1** et **P1-2**. Sans Avancé, l’intégrité n’a pas d’adresse ; sans statut vivant, l’introuvable reste muet (**[INCONNU]** DESIGN.md §3.83 affichage live).
- **Fichiers / modules impactés** :
  - `src/app_media/lot.rs`, `src/app_media/actions.rs` (`recycle`), `src/app_update/videos.rs`
  - `src/video.rs`, `src/mpv_integrite.rs`
  - `src/app_interface.rs` (sévérité persistante pour 83)
  - `src/ui_parametres/` (bandeau P1-2 — recette, pas double UI)
  - `src/i18n/*`
  - `README.md`, `CHANGELOG.md`
- **Risques techniques identifiés** :
  - DESIGN.md §3.83 : affichage live du message mpv **[INCONNU]** — le lot consiste à **garantir** l’écriture + lecture, pas à supposer qu’elle existe.
  - Auto-effacement P0-1 vs erreur persistante : « mpv introuvable » **ne doit pas** disparaître au bout de 3 s tant que la condition tient.
  - Recyclage (13) : statut info, pas erreur, pour ne pas crier au loup.
- **Critères d’acceptation** :
  1. Session sans `mpv.exe` à côté de l’exe (environnement de test contrôlé) : message lisible compact **et** étendu ; images continuent.
  2. Avancé : état d’intégrité cohérent avec ce qui s’est passé (vérifié / échec / pas encore).
  3. Recyclage : au moins un message info visible une fois, pas un bandeau d’erreur.
  4. Remettre `mpv.exe` : les vidéos repartent au lot suivant sans réinstaller l’app.
  5. Contrainte MAO : pas de décodage image Vitral ; mpv toujours muet.
- **Traductions nécessaires** : `IntegriteMpvEtat` — ×6. Réemploi `TitreIntegriteMpv` et messages statut recycle / mpv déjà au catalogue.

---

### P1-6 — Dictionnaire wording + accents FR

- **Nom du lot** : Un vocabulaire, accents FR, Favoris désambiguïsés.
- **Couches** : frontend (libellés uniquement, zéro layout) ; backend (tray : item Favoris → « Jouer les favoris ») ; doc (README aligné sur les nouveaux mots).
- **Objectif utilisateur** : un seul mot par état ; plus de FR sans accent ; plus de confusion entre filtre FAVORIS et playlist favoris.
- **Périmètre** :
  - **Change** : règle « capitales = état, minuscules = action » ; puits arrêtés = À L’ARRÊT (plus « cycle arrêté ») ; tooltip NOIR = écran noir sans quitter ; « Plusieurs vidéos simultanées » ; « débannie » ; case PROFIL + item tray = « Jouer les favoris » ; filtre table et onglet restent « FAVORIS ».
  - **Ne change pas** : layouts, couleurs, 87 fonctions, C8 (pas de reset hotkeys), tray plat.
- **Dépendances** : P0-4 livré (sinon on relivre 6 langues « à l’aveugle » sans pouvoir recetter le ComboBox). Tous les libellés **nouveaux** des lots P0/P1 déjà posés doivent passer dans ce dictionnaire (relecture unique).
- **Fichiers / modules impactés** :
  - `src/i18n/fr.rs` (priorité accents) + `en.rs`, `pt.rs`, `es.rs`, `hi.rs`, `zh.rs`, `mod.rs` (`TrKey`)
  - `src/ui_bas/compact.rs`, `src/ui_bas/etendu.rs` (chaînes encore hardcodées éventuelles)
  - `src/ui_parametres/profils.rs`, `src/ui_parametres/systeme.rs`
  - `src/tray/construction.rs`, `src/tray/specs_profils.rs`
  - `README.md`, `CHANGELOG.md`
- **Risques techniques identifiés** :
  - Clés partagées : changer « Favoris » sur la case profil sans toucher le filtre table / onglet (trois appels `tr` distincts aujourd’hui ou non — vérifier avant de fusionner).
  - Tray Win32 : longueur « Jouer les favoris » vs « Favoris » dans le sous-menu.
  - HI/ZH : ne pas « corriger » des traductions existantes hors le périmètre wording listé (scope creep).
- **Critères d’acceptation** :
  1. Aucune occurrence live de « cycle arrêté » ; l’état correspondant affiche À L’ARRÊT.
  2. Survol NOIR : tooltip précise « sans quitter » ; tray « Écran noir / Quitter » inchangé sémantiquement (quitte vraiment).
  3. FR : « Plusieurs vidéos simultanées » et « débannie » avec accents.
  4. Case profil + tray : « Jouer les favoris » ; puces historique / onglet : FAVORIS.
  5. Les 6 langues ont des valeurs pour les clés nouvelles de ce lot ; relance après changement de langue : tray + UI cohérents (P0-4).
- **Traductions nécessaires** : `TooltipEcranNoirSansQuitter`, `LibJouerFavoris` — ×6. Valeurs corrigées relivrées ×6 pour les clés existantes concernées (`ChkPlusieursVideos`, libellé débannir, etc.) — **pas** de nouvelles clés pour ces corrections de valeur.

---

### P1-7 — Hover CTA Démarrer

- **Nom du lot** : Retour visuel Démarrer (PRIMARY_HOVER / ACTIVE).
- **Couches** : frontend uniquement (`couleur_bouton_primaire` / CTA compact-étendu) ; doc (CHANGELOG, une ligne).
- **Objectif utilisateur** : au survol et au clic de Démarrer, un retour visuel net, pour ne plus douter (historique double-clic).
- **Périmètre** :
  - **Change** : câbler les jetons `PRIMARY_HOVER` / `PRIMARY_ACTIVE` **existants** sur le CTA Démarrer (chrome + filet actuel).
  - **Ne change pas** : CTA Arrêter (reste oxide / oxide_dim) ; NOIR ; carrés transport ; thème Papier **[À CONFIRMER]** contraste toolbar Dossiers (P2, pas ce lot) ; pas de motion/animation.
- **Dépendances** : aucune P1. Peut se glisser dès P0 recetté. Recette thèmes Clair/Sombre obligatoire.
- **Fichiers / modules impactés** :
  - `src/ds/tokens.rs` (`PRIMARY_HOVER`, `PRIMARY_ACTIVE`)
  - `src/ds/widgets.rs` (`couleur_bouton_primaire` — déjà testé unitairement, **non câblé** au CTA live)
  - `src/ui_bas/compact.rs`, `src/ui_bas/etendu.rs` (même bande transport)
  - `CHANGELOG.md`
- **Risques techniques identifiés** :
  - DESIGN.md §11-17 : commentaires PRIMARY vs implémentation oxide plate. Le CTA Démarrer n’utilise **pas** `couleur_bouton_primaire` aujourd’hui — le lot est un branchement, pas un nouveau jeton.
  - Thème Papier : PRIMARY conçu pour sombre ? Vérifier lisibilité Clair (encre sur hover).
  - Ne pas appliquer le hover « primaire » à Arrêter (oxyde) ni à Ajouter un dossier toolbar (blanc forcé, P2).
- **Critères d’acceptation** :
  1. Compact et étendu : survol Démarrer = éclaircissement net ; clic = état ACTIVE visible.
  2. Arrêter : pas le même hover violet/primary ; oxide conservé.
  3. CTA inerte si `bascule_disponible()` faux : pas de hover « cliquable ».
  4. Clair et sombre : contraste acceptable à l’œil.
  5. Un simple clic démarre (pas besoin de double-clic) — non-régression `pending_bascule`.
- **Traductions nécessaires** : aucune.

---

### P1-8 — Confirmation « Tout supprimer » sur rangée dédiée

- **Nom du lot** : Toolbar Dossiers stable pendant la confirmation.
- **Couches** : frontend (`src/ui_parametres/dossiers.rs`) ; backend (même action `action_tout_retirer`) ; doc (CHANGELOG).
- **Objectif utilisateur** : au moment de tout retirer, Filtrer et le reste de la toolbar restent à leur place ; Confirmer / Annuler s’affichent **dessous**, toujours in-place (pas de modale).
- **Périmètre** :
  - **Change** : rangée conditionnelle sous la toolbar 2×2 ; Filtrer / Tout supprimer ne sont plus remplacés par Confirmer / Annuler.
  - **Ne change pas** : esprit in-place (pas de ContentDialog) ; libellés existants (LIGHT_RED / COLOR_ERROR constatés — **pas** un restyle couleur dans ce lot) ; fonction 20.
- **Dépendances** : aucune. P1-6 peut avoir retouché « Annuler » / « Confirmer » — ordre indifférent si les clés restent.
- **Fichiers / modules impactés** :
  - `src/ui_parametres/dossiers.rs`
  - `src/ui.rs` (`action_tout_retirer`)
  - `CHANGELOG.md`
- **Risques techniques identifiés** :
  - Hauteur liste : une rangée de plus réduit le scroll. Acceptable ; ne pas cacher les chips.
  - Double clic accidentel : Confirmer reste un 2ᵉ geste explicite (ne pas fusionner avec Tout supprimer).
- **Critères d’acceptation** :
  1. Clic Tout supprimer : Filtrer reste visible et cliquable ; Confirmer / Annuler apparaissent **sous** la toolbar.
  2. Annuler : retour à l’état initial, dossiers intacts.
  3. Confirmer : liste vide, persist, refresh (même qu’aujourd’hui).
  4. Liste déjà vide : Tout supprimer reste désactivé, pas de rangée fantôme.
  5. Thème clair/sombre : Confirmer toujours identifiable comme destructif.
- **Traductions nécessaires** : aucune (`BtnConfirmerRetraitTout`, `BtnAnnuler`, `BtnToutSupprimer`, `BtnFiltrer`).

---

## 3. Lots P2 (plus tard, optionnels)

Familles uniquement — pas de détail d’implémentation.

- **Historique enrichi** — Puces EN COURS / PRÉCÉDENTES (et éventuellement JOURNAL horodaté, « Effacer l’historique » via clés orphelines). Peut remplacer le panneau revue (C1 bis) le jour où le produit le décide ; jusque-là `revue.rs` reste le chemin A1.
- **Tray riche** — Sous-menus par écran M{n} (seek, ban, favori, Ouvrir), tooltip (profil + dernier message). Dépend des **[À CONFIRMER]** états enabled des items tray. A1 garde le menu plat ; le README n’anticipe pas ce tray.
- **Couleur** — Seeks re-colorés en neutre (sable/cyan réservés au type média) ; trancher les deux échelles typo de `src/ds/tokens.rs` ; hover CTA déjà traité en P1-7.
- **Compact** — Corbeille dans les puits (C3, réévaluation seulement si demande réelle) ; menu ⋯ de pied si le pied sature après P0-5 / P1-3 ; **saisie clavier de l’intervalle** (clic sur le chiffre `N s`) — constat recette 2026-08-30, spec `docs/archive/specs/2026-08-30-intervalle-saisie-clavier.md`, seulement si le pied ± survit.
- **Doc & dette** — README aligné sur le tray **plat** (C7) ; retrait des modules dead une fois la revue tranchée pour de bon ; élision gauche à la place du `.truncate()` table (§11-18) ; contraste toolbar « Ajouter un dossier » en Papier **[À CONFIRMER]**.
- **Identité** — Titre « Vitral » dans l’en-tête (Bahnschrift du dead_code ou autre), fenêtre aujourd’hui anonyme hors chrome OS.
- **B à instruire** — Flyout au clic gauche tray (clic aujourd’hui inerte, **[À CONFIRMER]** faisabilité eframe) ; seulement ensuite Pupitre / Atelier ; palette de commandes en dernier. Hors livrable A1.

---

## 4. Ordre de livraison recommandé

### Séquence

`P0-1 → P0-2 → P0-3 → P0-4 → P0-5 → P1-1 → P1-2 → P1-5 → P1-3 → P1-4 → P1-6 → P1-7 → P1-8`

P1-7 et P1-8 sont interchangeables après P1-6 (pas de dépendance). P1-3 peut glisser juste après P0-5 si on veut la cadence étendue plus tôt ; la séquence ci-dessus privilégie d’abord **toutes les adresses Paramètres** (Raccourcis, Avancé, mpv) avant les pieds.

### Justification

| Rang | Lot | Pourquoi ici |
|---|---|---|
| 1 | P0-1 | Plus petit delta, plus gros gain ; débloque P0-5 et P1-5 ; aucun lot UI ne doit plus écrire dans le vide. |
| 2 | P0-2 | Deux hotkeys publicisées mentent ; risque fenêtre le plus élevé — le traiter **avant** le tray restaurateur pour ne pas cumuler resize fantôme + restore de mode. |
| 3 | P0-3 | Geste quotidien le plus fréquent ; les tests `show_from_tray` changent de contrat une seule fois. |
| 4 | P0-4 | i18n déjà payée ; permet de recetter tous les lots suivants dans 6 langues (dont tray retexté). |
| 5 | P0-5 | S’appuie sur P0-1 ; referme le Daily 480. Fin du P0 = produit **honnête**. |
| 6 | P1-1 | 5ᵉ onglet, Général lisible ; socle de la piste à 6 puces. |
| 7 | P1-2 | 6ᵉ onglet ; 73/74 explicitement hors UI. |
| 8 | P1-5 | Branche les messages mpv/recyclage sur P0-1 + l’adresse P1-2. |
| 9 | P1-3 | Fonction 9 dans les deux vues ; pied étendu déjà porteur du reset (P0-5). |
| 10 | P1-4 | Onboarding ; deep-link Dossiers une fois les onglets P1-1/2 stables. |
| 11 | P1-6 | Une passe wording **après** que les surfaces existent (sinon on traduit deux fois). |
| 12 | P1-7 | Cosmétique à haut levier, zéro i18n, isolé. |
| 13 | P1-8 | Isolé Dossiers ; en dernier pour ne pas mélanger avec le deep-link P1-4. |

**Valeur utilisateur** : après P0, plus de mensonge (statut, revue, tray, langue, cycle). Après P1-2/5, plus de capacité persistée sans adresse (sauf 73/74 documentés). Après P1-3/4, plus d’aller-retour de vues pour la cadence et l’onboarding. P1-6/7/8 = lisibilité et politesse.

### Points de décision produit (ne pas laisser un lot les trancher en silence)

1. **Revue au masquage (P0-3)** : restaurer le panneau revue ouvert, ou le fermer en hide ? Décision à figer à la recette P0-3.
2. **Forme du reset compact (P0-5)** : bouton inline dans la bande message **ou** chip pied — une seule forme.
3. **Périmètre Avancé (C6)** : 73/74 restent hors UI jusqu’à décision contraire **écrite** (durées presets 74 encore **[INCONNU]**).
4. **Item tray d’ouverture (P0-3)** : réemploi `TrayOuvrirFenetre` vs nouvelle `TrayAfficher`.
5. **Deep-link Dossiers (P1-4)** : strictement CTA état vide, pas l’engrenage générique.
6. **Tray plat vs riche** : riche = P2, après mesure **[À CONFIRMER]** enabled items. A1 = plat + README plus tard (famille Doc).
7. **Modalité revue long terme (C1 bis)** : puces EN COURS / PRÉCÉDENTES = P2, pas un « petit extra » dans P0-2.
8. **Bouton reset raccourcis (C8)** : interdit dans P1-1 tant que le produit ne le redemande pas explicitement.
9. **Piste B / Flyout** : hors A1 ; n’ouvrir qu’après vie réelle d’A1.

---

## 5. Check-list de recette A1

Vérifications **transverses** (en plus des critères par lot). Échec d’un item = A1 non recettable, même si chaque lot a été « vert » isolément.

### Fonctions et MAO

- [ ] Les **87 fonctions** sont toujours déclenchables (live, orphelin rebranché, ou config / Avancé / JSON documenté pour 73/74). Aucune suppression.
- [ ] Pas d’entrée barre des tâches / Alt-Tab ; X et réduire = masquer ; rotation continue hors écran.
- [ ] Disque silencieux entre deux ticks ; persist seulement sur action utilisateur.
- [ ] Les **6 hotkeys** (V, B, N, P, Espace, W) : fenêtre visible, fenêtre masquée, DAW au premier plan. V/B montrent la revue (P0-2). W suit le tray restaurateur (P0-3).
- [ ] Tray **plat** : Vitral/Afficher ; Démarrer/Arrêter ; suivant ; précédent ; Pause ; Profils ; Écran noir / Quitter ; Quitter. Pas de seek/ban par écran.
- [ ] Tray restaurateur testé dans les **3 modes** (compact, étendu, Paramètres) + cas `--tray` premier réveil = compact.
- [ ] Mono-instance : 2ᵉ lancement réveille avec la **même** règle de restauration.
- [ ] « Écran noir / Quitter » quitte ; bouton NOIR compact n’est pas un quit ; tooltip NOIR = sans quitter (P1-6).

### Surfaces et thèmes

- [ ] Toute **nouvelle** surface (bande status, revue, LANGUE, onglets Raccourcis/Avancé, intervalle étendu, pied vide, rangée confirm Dossiers, hover Démarrer) lisible en **Clair (Papier)** et **Sombre (Graphite)** ; spot-check Ardoise / Perso si jetons ouverts.
- [ ] Ligne de statut : hauteur 0 si vide ; erreurs persistantes (mpv introuvable) **non** auto-effacées ; infos (scan) auto-effacées.
- [ ] Revue : zéro élargissement de fenêtre sans panneau visible ; Fermer / Échap ; seek −10 présent.
- [ ] Paramètres : **6** onglets en fin de P1 ; Général sans raccourcis ni 71/72 ; 73/74 absents de l’UI.

### Langue et tray

- [ ] ComboBox LANGUE : 6 endonymes ; changement **repeint l’UI et le menu tray** sans relance ; persist OK.
- [ ] HI et ZH : glyphes lisibles (Nirmala / YaHei ou repli) ; pas de boutons vides.
- [ ] Toutes les **nouvelles** clés de ce plan existent dans FR · EN · PT · ES · HI · ZH (liste de contrôle ci-dessous).

### Régressions ciblées (constat DESIGN.md)

- [ ] Intervalle : compact **et** étendu (après P1-3) ; min **1 s** (recette 2026-08-30). Saisie clavier = P2, pas A1.
- [ ] Reset cycle : étendu **et** compact (après P0-5) ; même effet.
- [ ] État vide : Vue étendue + intervalle + aide X ; Paramètres CTA → Dossiers ; engrenage hors vide ≠ forcer Dossiers.
- [ ] Toolbar Dossiers : Filtrer visible pendant Confirmer / Annuler (P1-8).
- [ ] Hover Démarrer visible ; Arrêter inchangé ; un clic suffit.
- [ ] Corbeille **absente** des puits ; présente table / Bannis / revue.
- [ ] Favoris : « Jouer les favoris » ≠ filtre FAVORIS ≠ onglet.
- [ ] `interface.status` n’est plus une impasse : au moins scan, précédent impossible, cycle épuisé, mpv, erreur corbeille, dernier profil ont un chemin visuel.

### Doc et non-régression outillage

- [ ] CHANGELOG `[Non publié]` mentionne A1 par lots, pas une liste de « nouvelles features » hors synthèse.
- [ ] README : ne plus promettre seek/ban tray ni « Ouvrir la fenêtre » si le code est plat (alignement complet = famille P2 Doc ; a minima **ne pas aggraver** l’écart pendant A1).
- [ ] Windows 10 : reste **[À CONFIRMER]** non testé — ne pas affirmer la compatibilité.
- [ ] Chemin `diagnostic.log` affiché = chemin réel écrit par `diag::init`.

### Inventaire des nouvelles clés i18n à recetter (×6)

`StatusLigne` · `SeekMoinsDixRevue` · `TrayAfficher` (sauf réemploi explicite de `TrayOuvrirFenetre`) · `BtnRecommencerCycleInline` · `OngletRaccourcis` · `OngletAvance` · `BandeSynchronisation` · `BandeHistoriqueAvance` · `BandeVideoAvance` · `BandeDiagnostic` · `BtnOuvrirDiagnostic` · `AideEtatVideMasquer` · `EtatVideIntervalleHint` · `IntegriteMpvEtat` · `TooltipEcranNoirSansQuitter` · `LibJouerFavoris`

Clés **orphelines réutilisées** (pas dans la liste « nouvelles », mais à poser) : bande LANGUE, hors_cloud, historique mémoire + confirmation, `TitreIntegriteMpv`, libellés revue, `StatutScanEnCours` et messages métier déjà écrits.

---

*Fin du plan A1. Toute ouverture de C1–C9, toute fonction 88+, tout code, tout restyle hors lots, sortent du périmètre de ce fichier.*
