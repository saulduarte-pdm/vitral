# Recette manuelle — Redesign A1 (Vitral 0.16)

Le redesign A1 (lots P0 et P1) est déjà dans le dépôt. Cette recette vérifie le comportement runtime sur Windows 11 : tray, hotkeys globaux, mpv, ancrage, i18n. Périmètre : **P0 + P1 uniquement**. Ne pas recetter P2, ni la saisie clavier d’intervalle, ni le DPI mixte. Sources : `CHANGELOG.md` `[Non publié]`, `PLAN-A1.md`, analyse Grok. `SYNTHÈSE-DESIGN.md` n’est pas une spec d’implémentation.

Cocher chaque case après exécution. Un item non confirmable sans l’app (DAW, tray Win32, SHA mpv réel) reste ouvert jusqu’à passage réel — ne pas le signer sur lecture de code.

## Prérequis

- Windows 11, build **release** du HEAD qui contient A1 (`target\release\vitral.exe`).
- Station proche MAO : une autre app (idéalement une DAW) au premier plan pour les tests masqués / hotkeys.
- **Session mpv présent** : `mpv.exe` à côté de `vitral.exe`. **Session mpv absent** : le déplacer hors du dossier (ne pas le supprimer définitivement).
- Au moins un dossier d’images. Une playlist **minuscule** (assez d’images pour tout voir vite) pour le cycle épuisé.
- ComboBox LANGUE : FR, EN, PT, ES, HI, ZH. Pour HI/ZH, noter si Nirmala / YaHei sont installées.
- Optionnel : cocher « Toujours démarrer en vue étendue » pour le test kill processus.
- Lancer aussi une fois avec `--tray` (premier réveil de session → compact).

---

## Checklist de recette

### Fonctionnel

- [x ] **Rafraîchir → « Analyse des dossiers… » visible puis disparition (~6 s)**

  **Comment tester.** Avec au moins un dossier, cliquer Rafraîchir (onglet Dossiers ou équivalent). Observer la ligne sous la bande statut en compact, puis en étendu.

  **Résultat attendu.** Message info visible tout de suite, puis disparition seule vers 6 s. Pas de bandeau fantôme une fois vide.

- [ ] **Playlist minuscule → ambre « Toutes les images ont été vues » + Recommencer ; même effet que le pied étendu**

  **Comment tester.** Playlist assez petite pour tout voir. Attendre l’épuisement en compact. Cliquer « Recommencer le cycle ». Répéter en étendu via « Réinitialiser le cycle ». Ne pas tester en mode favoris (le CTA n’y apparaît pas).

  **Résultat attendu.** Ligne ambre persistante + bouton inline en compact. Les deux boutons vident les vues et relancent. Message et CTA disparaissent après reset.

  **Notes / pièges.** Si `cycle_epuise` est vrai, la ligne ignore `status` et force le message ambre + CTA. Une erreur mpv pendant l’épuisement peut être masquée — noter si ça arrive (voir mémo).
   testeur: y pas de ligne ambre mais les features sont ok 

- [x] **Fond précédent sans pile → message lu**

  **Comment tester.** Session neuve (pas de recul). Appuyer ◀◀, item tray « Fond précédent », ou `shift+control+KeyS`.

  **Résultat attendu.** « Aucun fond précédent » (ou i18n) lu à l’écran, compact et étendu. Avertissement, TTL ~10 s.

- [x] **Tout supprimer : Filtrer reste ; Confirmer/Annuler dessous**

  **Comment tester.** Paramètres → Dossiers, au moins un dossier. Cliquer Tout supprimer. Liste vide : vérifier qu’aucune rangée fantôme n’apparaît.

  **Résultat attendu.** Filtrer reste sur la toolbar. Confirmer / Annuler s’affichent **dessous**, in-place. Annuler referme la rangée ; Confirmer vide la liste.

- [x] **Démarrer : hover PRIMARY ; Arrêter oxide ; un clic suffit**

  **Comment tester.** Compact et étendu, thèmes Clair et Sombre. Survoler Démarrer, cliquer une fois, puis Arrêter. CTA inerte (0 dossier) : vérifier l’absence de hover cliquable.

  **Résultat attendu.** Survol Démarrer = éclaircissement PRIMARY ; clic = ACTIVE. Arrêter reste oxide. Un clic démarre. CTA inerte sans hover « cliquable ».

 testeur:Note s'assure que le tyri des dossier sont bien alphabetique
---

### Navigation

- [X] **Six puces, Raccourcis hors scroll Général, Avancé en dernier**

  **Comment tester.** Ouvrir Paramètres. Parcourir Général (thème, jetons, langue, profils, système, écrans) puis les puces. Onglet Avancé : quatre bandes (SYNCHRONISATION, HISTORIQUE, VIDÉO, DIAGNOSTIC). Vérifier l’absence de cases 73/74.

  **Résultat attendu.** Ordre : Général · Dossiers · Favoris · Bannis · Raccourcis · Avancé. Les 6 lignes de raccourcis sont visibles sans scroller Général. Avancé n’expose que 71/72/81/82. Chemin `diagnostic.log` = dossier de l’exe.

- [ ] **0 dossier → Vue étendue + Paramètres → Dossiers ; engrenage après sources ≠ force Dossiers**

  **Comment tester.** Config sans dossier (ou tout retirer). Pied vide : intervalle, Vue étendue, engrenage. Bouton Paramètres de cet écran. Puis ajouter une source, fermer, rouvrir via l’engrenage.

  **Résultat attendu.** Pied = INTERVALLE ± + Vue étendue + engrenage ; pas de Démarrer fantôme. Le bouton Paramètres de l’état vide ouvre **Dossiers**. L’engrenage, une fois des sources présentes, n’écrase pas l’onglet courant.

   testeur:non si tous dossier supprimer ps de pied  juste la ligne vide , mais ca me va au final , meme si avoir le le pied de controle comme dans compazct pourquoi pas avoir 

- [ ] **Revue : `shift+control+KeyR` = en cours, `shift+KeyZ` = précédentes ; Fermer + Échap**

  **Comment tester.** Rotation en cours, fenêtre compacte puis étendue. `shift+control+KeyR`, puis `shift+KeyZ` (après au moins un lot précédent). Fermer via le bouton et via Échap. Sur une ligne vidéo : seeks −10 / −1 / +1 / +10.

  **Résultat attendu.** `shift+control+KeyR` = « Images en cours » ; `shift+KeyZ` = « Images précédentes » (ou retour visible si pile vide). Panneau au-dessus des puits. Échap et Fermer referment. Seek −10 identique au puits (clé `LabelMoins10m`).
   testeur:
Revoir en cours Maj+Ctrl+R
Revoir précédentes Maj+Z
Fond suivant Maj+S
Fond précédent Maj+Ctrl+S
Pause / Reprise Win+Maj+D
Afficher / masquer la fenêtre Maj+Ctrl+J
---

### Persistance

- [X] **Langue, intervalle, hors_cloud, historique mémoire : relance OK**

  **Comment tester.** Changer langue, intervalle (plancher 1 s), case hors cloud, case historique mémoire (confirmation in-place à l’activation). Relancer l’exe. Vérifier `config.json`.

  **Résultat attendu.** Les quatre choix survivent. Historique mémoire : confirmation in-place ; pas de watcher disque. Intervalle identique compact / étendu.

- [x ] **X puis tray : même surface + même onglet**

  **Comment tester.** Compact → X → double-clic icône. Étendu → X → en-tête « Vitral » du menu. Paramètres sur un onglet non-Général → X → `shift+control+KeyJ`. Relance `--tray` puis premier affichage.

  **Résultat attendu.** Restauration compact / étendu / Paramètres **sur l’onglet**. Revue fermée au masquage (volontaire). Premier réveil session / `--tray` → compact. Sans mémoire de session → compact.

- [x] **Kill processus : compact (ou start_expanded), Paramètres fermés**

  **Comment tester.** Ouvrir Paramètres sur un onglet, tuer le processus, relancer. Variante : option « toujours étendu » cochée.

  **Résultat attendu.** `config.compact` disque. `show_settings` + onglet = session seulement. Après kill : compact (ou étendu si l’option), Paramètres fermés.

---

### Redimensionnement

- [X] **Revue ouverte : largeur selon lignes dessinées**

  **Comment tester.** Ouvrir la revue (`shift+control+KeyR`) avec chemins courts, puis avec chemins longs si possible. Observer la largeur.

  **Résultat attendu.** Largeur suit les lignes **dessinées**. `review_needed_w` est consommé au rendu ; pas d’élargissement si le panneau n’est pas dessiné.

  **Notes / pièges.** Chemins longs : élargissement réel à confirmer à l’œil (non signable sur le code).

- [X] **Revue fermée / Paramètres : retour 480 ou 760, pas de largeur fantôme**

  **Comment tester.** Fermer la revue. Ouvrir Paramètres (760). Fermer Paramètres vers compact (480) puis étendu (760).

  **Résultat attendu.** Compact 480, étendu/Paramètres 760. Aucune largeur fantôme après fermeture de revue.

- [X] **Ancrage bas-droite, pas hors zone de travail**

  **Comment tester.** Apparition/disparition de la ligne de statut, ouverture revue, hide/show. Multi-écran si dispo. Pin écran ≠ écran du tray si déjà configuré.

  **Résultat attendu.** Console ancrée bas-droite, clampée dans la zone de travail. Pas hors écran.

  **Notes / pièges.** DPI mixte et proportions compacte = backlog 2026-08-30, hors A1. Noter un étirement éventuel sans bloquer A1.

---

### i18n / UTF-8

- [X] **6 langues ComboBox ; tray retexté sans redémarrage**

  **Comment tester.** Paramètres → Général → LANGUE. ComboBox texte (pas de drapeaux). Chaque langue, ouvrir le menu clic droit tray.

  **Résultat attendu.** FR · EN · PT · ES · HI · ZH. UI repeinte et tray retexté sans redémarrer. Persist `config.language`.

- [X] **FR : À L'ARRÊT, débannie, simultanées, Jouer les favoris vs FAVORIS**

  **Comment tester.** Langue FR. Puits arrêtés. Bannir puis débannir. Case profil + item tray. Filtre table et onglet Favoris.

  **Résultat attendu.** Puits = **À L'ARRÊT**. Accents FR sur débannie / simultanées. Case + tray = **Jouer les favoris**. Filtre et onglet restent **FAVORIS**.

- [X] **HI/ZH lisibles dans Général (ou repli code langue)**

  **Comment tester.** Ouvrir Général, dérouler LANGUE jusqu’à HI et ZH. Sur une machine sans Nirmala / YaHei, vérifier le repli.

  **Résultat attendu.** Devanagari et chinois lisibles tant que Général est affiché (fontes chargées puis libérées). Sinon codes `HI` / `ZH` lisibles, pas de carrés vides.

  **Notes / pièges.** Fontes absentes = repli code, pas un échec A1.

---

### Tray / hotkeys

> **ATTENTION** — Avant toute recette manuelle, lire `%APPDATA%\Vitral\config.json` pour vérifier les combinaisons réelles. Les défauts README (Win+Maj+V/B/N/P/Espace/W) ne correspondent pas à la configuration par défaut du dépôt.
>
> Combinaisons réelles lues dans `config.json` (bloc `hotkeys`) :
> `review_current` = `shift+control+KeyR` - `review_previous` = `shift+KeyZ` - `next` = `shift+KeyS` - `previous` = `shift+control+KeyS` - `pause` = `super+shift+KeyD` - `window` = `shift+control+KeyJ`.

- [X ] **Clic gauche icône inerte ; clic droit menu plat**

  **Comment tester.** Clic gauche simple sur l’icône. Clic droit. Double-clic pour afficher.

  **Résultat attendu.** Clic gauche inerte (pas de Flyout). Menu plat, sans sous-menu par écran. Profils reste un sous-menu. README déjà aligné.

  **Notes / pièges.** Tray Win32 : à juger sur l’icône réelle, pas sur un mock.

- [ x] **Suivant / précédent / pause / fenêtre masqués**

  **Comment tester.** Masquer (X). DAW au premier plan. `shift+KeyS`, `shift+control+KeyS`, `super+shift+KeyD`, `shift+control+KeyJ`.

  **Résultat attendu.** `shift+KeyS` / `shift+control+KeyS` / `super+shift+KeyD` agissent masqués (suivant / précédent / pause). `shift+control+KeyJ` affiche et restaure la dernière surface. Pas d’entrée Alt-Tab rien que pour le hotkey.

  **Notes / pièges.** Hotkeys globaux sous DAW : non confirmables sans exécuter. Si la combo est avalée par la DAW, le noter.
 testeur:mais quand est il de larret des detection plein ecrazn ?

- [ ] **`shift+control+KeyR` et `shift+KeyZ` : affichage réel ; noter Focus `shift+KeyZ` et cas masqué/Paramètres**

  **Comment tester.** Fenêtre visible : `shift+control+KeyR` puis `shift+KeyZ`. Fenêtre masquée : `shift+control+KeyR` puis `shift+KeyZ` (noter si la fenêtre se montre). Depuis Paramètres : `shift+control+KeyR` puis `shift+KeyZ` (noter si le panneau est invisible). Comparer si `shift+control+KeyR` amène la fenêtre au-dessus de la DAW et si `shift+KeyZ` le fait aussi.

  **Résultat attendu.** Visible : panneau réel, plus dead. **À noter (décisions ouvertes, pas un fail automatique A1)** : `shift+KeyZ` n’envoie pas `Focus` (**[HYPOTHÈSE]** : reste sous la DAW) ; masqué = revue posée sans `show_from_tray` (décision D1 = A) ; Paramètres = état posé, panneau invisible jusqu’à fermeture (décision D2 = A).
 testeur:les raccourci c pas clair pas les bon ezt tu en utlise dautre que la ligne dans les parametre si oui il devrait etre parameterblze 
---

### mpv

- [x] **Sans mpv.exe : erreur persistante, images OK, pas de ban définitif**

  **Comment tester.** Session sans `mpv.exe` à côté de l’exe. Dossier mixte image + vidéo. Lancer la rotation. Vérifier qu’aucune vidéo n’est marquée illisible pour toujours (`unreadable` / `state.json`).

  **Résultat attendu.** Erreur persistante (pas de TTL 6/10 s). Images continuent. Pas d’écran noirci pour rien. Vidéos restées tirables.

- [x] **Avancé : état intégrité ; vidéo non bloquante**

  **Comment tester.** Paramètres → Avancé → VIDÉO, avant puis après une tentative vidéo. SHA : conforme / non conforme / inconnu (build sources) / indisponible / absent.

  **Résultat attendu.** Bandeau lecture seule, jamais bloquant. Absent prime sur un SHA déjà calculé. Vidéo lancée même si SHA non conforme (session avec mpv).

  **Notes / pièges.** SHA réel = release avec `VITRAL_MPV_SHA256`. Build local = souvent « inconnu ».

- [x] **Remettre mpv.exe → lot suivant OK**

  **Comment tester.** Après la session sans mpv, remettre `mpv.exe` à côté de l’exe. Attendre le lot suivant (pas forcément un reset de cycle).

  **Résultat attendu.** Vidéos au lot suivant, sans réinstaller, sans vider `unreadable` à la main.

---

### Non-régression MAO

- [x] **Pas d’entrée Alt-Tab / barre des tâches une fois masqué**

  **Comment tester.** X pour masquer. Alt-Tab, barre des tâches, survol miniatures. Relancer l’exe (2ᵉ instance) pendant une instance déjà ouverte.

  **Résultat attendu.** Aucune entrée Vitral une fois masqué. 2ᵉ lancement réveille la même surface (même règle que le tray).

  **Notes / pièges.** eframe / Win11 / `hide_to_tray` / `appliquer_ex_style_masquage` : juger à l’œil, pas au code.

- [ x] **X / réduire = masquer, rotation continue**

  **Comment tester.** Rotation en cours. X, puis réduire. Vérifier les fonds. Quitter seulement via tray / pied étendu.

  **Résultat attendu.** Masquage, rotation continue. X ne quitte pas.

- [ ] **Pas de décodage image Vitral ; disque silencieux hors action**

  **Comment tester.** Rotation images seule, pas d’action utilisateur pendant plusieurs ticks. Observateur disque / CPU sobre (Gestionnaire des tâches suffit).

  **Résultat attendu.** Pas de décodage image dans Vitral (shell). Pas de watcher. Écritures disque seulement sur action (config/état).
 testeur:dur a dire
---

## Critères de sortie

A1 est **recette passée** quand :

1. Toutes les cases Fonctionnel, Navigation, Persistance, Redimensionnement, i18n, mpv et MAO sont cochées (ou un écart est consigné avec reproduction).
2. Les items Tray / hotkeys `shift+control+KeyR` et `shift+KeyZ` sont **exécutés** : le comportement masqué, sous Paramètres, et le Focus `shift+KeyZ` sont **notés** (décision produit dans `MEMO-DECISIONS-A1.md`, pas un lot P0/P1 nouveau).
3. Aucune régression MAO (Alt-Tab, X = masquer, disque silencieux, pas de décodage image).
4. Les specs 2026-08-30 (saisie intervalle, DPI mixte) et tout P2 restent hors verdict.

Ne pas déclarer le redesign terminé sur la seule lecture du code. Un échec sur Focus `shift+KeyZ` / revue masquée n’ouvre pas P2 : une décision d’une ligne, puis un patch ciblé si besoin (`MEMO-DECISIONS-A1.md`).

quanbd je met x c ok pour la partier mais des commentaire peuvent etre mis. 
note diverse:
1: les message erreur image banni , cela doit garder dans le log mais à lecran initule , la dispartion direct de limager fait la confirmlation du ban . gloabemelment horis un  msg erreur ou la reviex en cours je veux pas d'affic hage de message en vue compacte. 
2:reoivr le choiix des poiciles ou donner carrement la possiblite dce cuistom la police.
3: bann et historique doivent edtre trie avec le dernier element en haut de la liste.

et quand je quitte les fav , il mes 2 images qui disparaisse desuite comme si leurs temps s'ettait ecoule en arrier plan .
