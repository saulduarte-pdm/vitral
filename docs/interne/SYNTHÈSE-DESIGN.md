# SYNTH├êSE-DESIGN.md ÔÇö Meilleures id├®es des 3 audits

| M├®tadonn├®e | Valeur |
|---|---|
| Date | 2026-08-29 |
| Sources | `docs/DESIGN.md` (constat live, 87 fonctions, 13 sections) ; `GROK-AUDIT-REDESIGN.md` (Grok 4.6) ; `FABL-AUDIT-REDESIGN.md` (Fable 5) ; `KIMI-AUDIT-REDESIGN.md` (Kimi K3) |
| R├¿gles | 100 % des 87 fonctions conserv├®es (orphelines et config-seules incluses). App Windows 11 native, contrainte MAO (tray, pas d'Alt-Tab, X = masquer, z├®ro d├®codage image en RAM, disque silencieux). Z├®ro code. i18n : tout nouveau libell├® pr├®vu en 6 langues (FR ┬À EN ┬À PT ┬À ES ┬À HI ┬À ZH ÔÇö noms de cl├®s seulement). |
| Convergence majeure | Les trois audits recommandent **A1** en premier et identifient les m├¬mes quatre plaies : statut muet, revue fant├┤me, langue inaccessible, tray destructeur de contexte. |

---

## 1. Top 10 des id├®es (tous mod├¿les)

| # | Nom court | Probl├¿me adress├® (r├®f. DESIGN.md ┬º11) | Mod├¿le(s) | Impact | Effort | Risque / d├®pendance |
|---|---|---|---|---|---|---|
| 1 | **Statut vivant** ÔÇö une ligne qui lit enfin `interface.status` (compact + ├®tendu, teinte par s├®v├®rit├®, auto-effacement, hauteur 0 si vide) | ┬º11-1 (barre de statut morte) : scan, cycle ├®puis├®, mpv, erreurs corbeille, ┬½ Aucun fond pr├®c├®dent ┬╗ invisibles | Grok + Fable + Kimi | **P0** | Faible | Aucun. R├®utilise des messages d├®j├á ├®crits. Pr├®alable ├á presque tout le reste (mpv, cycle, favoris vides). |
| 2 | **Revue rebranch├®e** ÔÇö Win+Maj+V/B affichent r├®ellement le panneau (fonctions 51ÔÇô54), avec parit├® seek ÔêÆ10 | ┬º11-2 (revue hotkeys sans ├®cran) : deux raccourcis publicis├®s qui ne font rien | Grok + Fable + Kimi (modalit├®s divergentes, voir ┬º2) | **P0** | Moyen | Choix de modalit├® (panneau `revue.rs` vs filtres de table). L'├®largissement fant├┤me de la fen├¬tre [├Ç CONFIRMER] doit cesser dans tous les cas. |
| 3 | **Tray restaurateur** ÔÇö ouvrir depuis le tray (double-clic, item, Win+Maj+W) restaure la **derni├¿re surface** au lieu de forcer le compact et fermer Param├¿tres | ┬º11-11 (show_from_tray destructif) | Grok (A1) + Fable (A1) + Kimi (A1) | **P0** | Faible | Cas ┬½ jamais ouverte ┬╗ ÔåÆ compact (comportement actuel). Les trois A2 gardent le force-compact : contradiction tranch├®e en ┬º2. |
| 4 | **Langue expos├®e** ÔÇö bande LANGUE dans Param├¿tres ÔåÆ G├®n├®ral (fonction 70, s├®lecteur et cl├®s i18n d├®j├á ├®crits) | ┬º11-3 (s├®lecteur de langue orphelin) : changer de langue = ├®diter un JSON | Grok + Fable + Kimi | **P0** | Faible | Forme du contr├┤le (drapeaux existants vs ComboBox texte) : voir ┬º2. Tray d├®j├á retext├® c├┤t├® backend. |
| 5 | **Cycle ├®puis├® avec issue en compact** ÔÇö message ┬½ Toutes les images ont ├®t├® vues ┬╗ enfin lu + action R├®initialiser le cycle accessible en 480 (chip cycle Grok / bouton inline Fable / menu Ôï» Kimi) | ┬º11-5 (reset seulement ├®tendu) + ┬º11-1 (message invisible) | Grok + Fable + Kimi | **P0/P1** | Faible | D├®pend de l'id├®e 1 (le message passe par le statut vivant). Forme du d├®clencheur ├á trancher (voir ┬º2). |
| 6 | **Onglet Raccourcis d├®di├®** ÔÇö les 6 lignes de capture sortent du fond du scroll de G├®n├®ral (livre la spec 2026-08-29 lot 3) | ┬º11-7 (raccourcis au fond de G├®n├®ral) | Grok (5 onglets) + Fable (6) + Kimi (6) | **P1** | Faible | Aucun. Contenu inchang├® (capture, ├ëchap, conflit rouge). |
| 7 | **Onglet Avanc├®** ÔÇö adresse pour les config-seules : hors_cloud (71), historique m├®moire (72) + confirmation, int├®grit├® mpv (82), diagnostic.log (81, bouton Ouvrir) ; 73/74 selon d├®cision ┬º2 | ┬º11-8 (capacit├®s config sans UI) : fonctions persist├®es inexpos├®es, i18n pr├¬te | Grok (bande AVANC├ë) + Fable (onglet) + Kimi (onglet) | **P1** | Moyen | P├®rim├¿tre exact 73/74 contest├® (voir ┬º2). Intervalles de session (74) : dur├®es des presets [INCONNU] dans le briefing. |
| 8 | **Intervalle en ├®tendu** ÔÇö le r├®glage de cadence (fonction 9) existe dans les deux vues, plus seulement en compact | ┬º11-5 (intervalle et reset selon la vue) | Grok (A1) + Fable (A1) + Kimi (A1) | **P1** | Faible | Les A2 de Grok et Fable gardent compact-only : contradiction tranch├®e en ┬º2. Place au pied ├®tendu (3 zones). |
| 9 | **├ëtat vide compl├®t├®** ÔÇö le pied vide (0 dossier) gagne Vue ├®tendue, l'intervalle, et un texte qui explique que X ne quitte pas | ┬º11-15 (├®tat vide sans Vue ├®tendue) + ┬º11-12 (Quitter absent du compact, ├á expliquer) | Grok + Fable + Kimi (variantes) | **P1** | Faible | Grok A2 assume de ne pas ajouter Vue ├®tendue au vide ÔÇö minoritaire. Kimi ajoute le deep-link Param├¿tres ÔåÆ onglet Dossiers. |
| 10 | **Dictionnaire wording + accents FR** ÔÇö un seul vocabulaire : ┬½ cycle arr├¬t├® ┬╗ ÔåÆ ├Ç L'ARR├èT, tooltip NOIR pr├®cis├® (┬½ ├ëcran noir, sans quitter ┬╗), ┬½ Plusieurs vid├®os simultan├®es ┬╗, ┬½ d├®bannie ┬╗, case Favoris relibell├®e ┬½ Jouer les favoris ┬╗ (lever l'ambigu├»t├® filtre / playlist) | ┬º11-16 (incoh├®rences wording) + P1-7 des audits (double notion Favoris) | Grok + Fable + Kimi (c┼ôur des trois A2) | **P1** | Faible | Re-livraison des valeurs corrig├®es en 6 langues. Kimi propose la r├¿gle ┬½ capitales = ├®tat, minuscules = action ┬╗. |

**Id├®es fortes hors top 10** (reprises en P2, ┬º3) : puces EN COURS / PR├ëC├ëDENTES dans l'historique (Grok A2, Fable A2) ; puce JOURNAL horodat├® (Fable A2) ; tray riche avec sous-menus par ├®cran M{n} (Fable A2, Kimi B) ; corbeille dans les puits (Fable A1 ÔÇö contest├®) ; hover CTA D├®marrer via PRIMARY_HOVER (les trois) ; confirmation ┬½ Tout supprimer ┬╗ sur rang├®e d├®di├®e (Fable, Kimi B) ; seeks re-color├®s en neutre (Fable A2, Kimi A2) ; Flyout au clic gauche tray (Fable B) ; palette de commandes (Kimi B) ; deux fen├¬tres Pupitre / Atelier (Grok B, Fable B).

---

## 2. Consensus et contradictions

### Consensus fort (ÔëÑ 2 audits, ici les 3 sauf mention)

| Id├®e | Qui | Note |
|---|---|---|
| Statut vivant (lecture d'`interface.status`) | 3/3, dans **toutes** leurs propositions | Le fix central unanime. Fable le formule en bande message, Kimi en ┬½ statut vivant ┬╗, Grok en ligne 2 de la bande statut ÔÇö m├¬me composant. |
| Rebrancher la revue (51ÔÇô54) + parit├® seek ÔêÆ10 | 3/3 | Modalit├® divergente (voir contradictions). |
| Exposer la langue (70) | 3/3 | Emplacement G├®n├®ral consensuel (le tray de Fable A2 est une variante additionnelle). |
| Tray restaurateur (dernier mode) | 3/3 en A1 | Leurs A2 gardent le force-compact ┬½ document├® ┬╗ ÔÇö mais les trois **recommandent A1**. |
| Onglet Raccourcis | 3/3 en A1 | 5ßÁë ou 6ßÁë puce selon le sort d'Avanc├®. |
| R├®-exposer hors_cloud (71) et int├®grit├® mpv (82) | 3/3 | 82 en lecture seule, non bloquant, cl├®s `TitreIntegriteMpv` pr├¬tes. |
| Intervalle aussi en ├®tendu | 3/3 en A1 | ÔÇö |
| Reset cycle atteignable en compact | 3/3 | Chip (Grok), bouton inline dans le message (Fable), menu Ôï» (Kimi). |
| ├ëtat vide : ajouter Vue ├®tendue au pied | Grok A1 + Fable + Kimi | ÔÇö |
| Corrections wording / accents FR | 3/3 | ÔÇö |
| Hover CTA D├®marrer avec les jetons PRIMARY_HOVER existants | 3/3 | Historique de double-clic (┬º11-17). |
| Tray **plat conserv├®** pour le premier chantier | 3/3 en A1 | Le tray riche est une ├®volution (Fable A2, Kimi B), pas un pr├®requis. |
| Pas d'undo in-app, Corbeille Windows = filet | 3/3 | D├®cision commune explicite. |
| Recommandation finale = A1 | 3/3 | Unanime. |

### Contradictions et arbitrages

| # | Contradiction | Positions | Recommandation |
|---|---|---|---|
| C1 | **Modalit├® de la revue** : monter le panneau `revue.rs` existant (Fable A1, Kimi A1, Grok A1 en bande ├®tendue) **vs** la dissoudre en filtres de table EN COURS / PR├ëC├ëDENTES sans panneau (Grok A2, Fable A2) | Panneau = code d├®j├á ├®crit, marche en compact ; filtres = z├®ro surface nouvelle mais force la bascule en ├®tendu depuis le 480 | **Monter le panneau existant** (consensus A1, moindre delta, fonctionne dans les deux vues). Les puces EN COURS / PR├ëC├ëDENTES restent une simplification possible en P2 ÔÇö si elles sont adopt├®es plus tard, `revue.rs` pourra ├¬tre retir├® ├á ce moment-l├á. |
| C2 | **show_from_tray** : restaurer le dernier mode (3├ù A1) vs conserver le force-compact document├® (3├ù A2, ┬½ le Daily veut le compact ┬╗) | ÔÇö | **Restaurer le dernier mode.** C'est un P0 dans les trois audits et leur reco unanime ; le Daily qui n'ouvre que le compact ne verra aucune diff├®rence, le power user cesse de perdre sa page Param├¿tres. |
| C3 | **Corbeille dans les puits** : oui (Fable A1, groupe ~232 px [HYPOTH├êSE largeur]) vs non (Grok A1 ┬½ Daily non destructif fichier ┬╗, Kimi A1 ┬½ puits satur├® ├á 480 ┬╗) | 1 contre 2 | **Non en premier lot.** Le ban couvre le geste quotidien ; la corbeille reste en table / Bannis / revue (qui, rebranch├®e, la ram├¿ne pr├¿s du compact). ├Ç r├®├®valuer en P2 si la demande ├®merge. |
| C4 | **Onglets Param├¿tres** : 5 (Grok ÔÇö Avanc├® en bande repli├®e dans G├®n├®ral) vs 6 (Fable, Kimi ÔÇö Avanc├® en onglet) vs 4 (les A2) | ÔÇö | **6 onglets** (G├®n├®ral ┬À Dossiers ┬À Favoris ┬À Bannis ┬À Raccourcis ┬À Avanc├®). Deux contre un, et l'onglet ├®vite d'allonger le scroll de G├®n├®ral que l'id├®e 6 vient justement de raccourcir. |
| C5 | **Forme du s├®lecteur de langue** : drapeaux stitch existants (Grok, Kimi) vs ComboBox texte ┬½ Fran├ºais / English / ÔÇª ┬╗ (Fable ÔÇö ┬½ pas d'ambigu├»t├® drapeau/langue ┬╗) | ÔÇö | **ComboBox texte.** Un drapeau Ôëá une langue (PT, ES, HI, ZH multi-pays) ; le combo est d├®j├á un composant live (profils, tri) ; les textures stitch restent inutilis├®es sans co├╗t. |
| C6 | **Config-seules 73 (couleurs de bandes) et 74 (intervalles de session)** : tout exposer (Fable A1, Grok A1) vs laisser 74 en config car effet [INCONNU] (Kimi A1) vs tout laisser (Grok A2, Kimi A2) | ÔÇö | **Exposer 71, 72, 81, 82 ; laisser 73 et 74 en config document├®e** pour le premier chantier. Kimi a raison : exposer un combo de presets dont les dur├®es et l'effet sont [INCONNU] dans le briefing serait pire que l'absence. D├®cision explicite Ôëá oubli (exigence de DESIGN.md ┬º12-1). |
| C7 | **Tray plat vs tray riche** (sous-menus par ├®cran M{n} : seek, ban, favori ÔÇö Fable A2, Kimi B ; conforme au README) vs menu plat conserv├® (Grok : ┬½ menu court = contrainte DAW ┬╗, README ├á corriger) | ÔÇö | **Tray plat conserv├®, README align├® sur le code** (P2 doc). Le tray riche est la meilleure id├®e ┬½ r├®gie sans fen├¬tre ┬╗ mais d├®pend de trous du briefing ([├Ç CONFIRMER] ├®tats enabled fins des items) ; ├á instruire en P2. |
| C8 | **Bouton ┬½ R├®initialiser les raccourcis ┬╗** : r├®introduire (Kimi, en hypoth├¿se) vs ne pas ramener en silence (Grok ÔÇö retrait volontaire spec 2026-08-29 lot 1) | ÔÇö | **Ne pas r├®introduire** sans d├®cision produit explicite : le retrait est document├® comme volontaire. ├Ç re-d├®cider s├®par├®ment, pas en catimini dans un lot UI. |
| C9 | **Rupture B** : deux fen├¬tres Pupitre/Atelier avec Alt-Tab pour l'Atelier (Grok B), Flyout clic-gauche + Atelier ├á rail (Fable B), fen├¬tre unique 640 ├á rail + palette + tray riche (Kimi B) | Trois visions incompatibles entre elles | **Aucune en premier chantier** (unanime chez les trois). La plus prometteuse ├á instruire ensuite : le **Flyout au clic gauche** de Fable (le clic gauche tray est aujourd'hui inerte ÔÇö surface gagn├®e sans rien casser), sous r├®serve [├Ç CONFIRMER] faisabilit├® eframe (borderless, fermeture au clic ext├®rieur). |

---

## 3. Plan d'action prioris├®

### P0 ÔÇö ├á faire en premier (r├®pare ce qui ment ou reste muet, sans rien d├®placer)

| # | Item | Pourquoi d'abord |
|---|---|---|
| P0-1 | **Statut vivant** (id├®e 1) | Neutralise une dizaine de fonctions d├®j├á ├®crites (5, 13, 15, 59, 83ÔÇª). Pr├®alable des items P0-4, P1-4, P1-5. Le plus petit delta pour le plus gros gain per├ºu (unanime). |
| P0-2 | **Revue rebranch├®e** (id├®e 2, modalit├® C1 : panneau existant, seek ÔêÆ10 ajout├®) | Deux des six raccourcis globaux sont aujourd'hui des mensonges publicis├®s dans Param├¿tres. Code d├®j├á ├®crit. |
| P0-3 | **Tray restaurateur** (id├®e 3, arbitrage C2) | Le geste le plus fr├®quent du produit d├®truit le travail en cours. Changement de comportement minuscule. |
| P0-4 | **Langue expos├®e** (id├®e 4, arbitrage C5 : ComboBox texte, bande LANGUE dans G├®n├®ral) | Investissement i18n 6 langues d├®j├á fait, z├®ro acc├¿s. Effort quasi nul. |
| P0-5 | **Cycle ├®puis├® : message lu + reset en compact** (id├®e 5) | Le Daily vit en 480 ; quand le stock est vu, l'app s'arr├¬te sans explication ni issue. S'appuie sur P0-1. |

### P1 ÔÇö ensuite (r├®├®quilibrage et adresses)

| # | Item |
|---|---|
| P1-1 | **Onglet Raccourcis** (id├®e 6) ÔÇö sort les 6 lignes du scroll de G├®n├®ral ; pas de bouton reset (C8). |
| P1-2 | **Onglet Avanc├®** (id├®e 7, arbitrage C6) ÔÇö hors_cloud, historique m├®moire + confirmation, int├®grit├® mpv lecture seule, diagnostic.log + Ouvrir ; 73/74 restent config document├®e. |
| P1-3 | **Intervalle en ├®tendu** (id├®e 8) ÔÇö pied bas ├á trois zones : INTERVALLE ┬▒ \| R├®initialiser le cycle \| Quitter. |
| P1-4 | **├ëtat vide compl├®t├®** (id├®e 9) ÔÇö Vue ├®tendue + intervalle au pied vide ; texte ┬½ X masque, Quitter vit dans le tray ┬╗ ; deep-link Param├¿tres ÔåÆ onglet Dossiers. |
| P1-5 | **mpv visible** ÔÇö ┬½ mpv.exe introuvable ┬╗ et recyclage relay├®s par le statut vivant ; bandeau int├®grit├® dans Avanc├® (coupl├® ├á P1-2). |
| P1-6 | **Dictionnaire wording + accents** (id├®e 10) ÔÇö ├Ç L'ARR├èT unifi├®, tooltip NOIR, accents FR, ┬½ Jouer les favoris ┬╗. |
| P1-7 | **Hover CTA D├®marrer** ÔÇö c├óbler PRIMARY_HOVER / ACTIVE existants (consensus 3/3, ┬º11-17). |
| P1-8 | **Confirmation ┬½ Tout supprimer ┬╗ sur rang├®e d├®di├®e** ÔÇö la toolbar (Filtrer) reste visible pendant l'action destructive (Fable A1, Kimi B). |

### P2 ÔÇö plus tard (le reste, par familles)

- **Historique enrichi** : puces EN COURS / PR├ëC├ëDENTES (Grok A2, Fable A2 ÔÇö peut alors remplacer le panneau revue, d├®cision C1 bis) ; puce JOURNAL horodat├® (Fable A2) ; ┬½ Effacer l'historique ┬╗ (cl├®s orphelines, Kimi).
- **Tray riche** : sous-menus par ├®cran M{n} (seek, ban, favori, Ouvrir ÔÇö Fable A2, Kimi B), tooltip enrichi (profil + dernier message) ; d├®pend de [├Ç CONFIRMER] ├®tats des items tray.
- **Couleur** : seeks re-color├®s en neutre, sable/cyan r├®serv├®s au type m├®dia (Fable A2, Kimi A2) ; trancher les deux ├®chelles typo de `tokens.rs`.
- **Compact** : corbeille dans les puits (C3, ├á r├®├®valuer) ; menu Ôï» de pied (Kimi) si le pied sature.
- **Doc & dette** : README align├® sur le tray plat (C7) ; retrait des modules dead une fois la revue tranch├®e (┬º11-19) ; remplacement du `.truncate()` de la table par l'├®lision gauche (┬º11-18) ; contraste toolbar ┬½ Ajouter un dossier ┬╗ en th├¿me Papier [├Ç CONFIRMER].
- **Identit├®** : titre ┬½ Vitral ┬╗ dans l'en-t├¬te (repris du dead_code Bahnschrift ou du Flyout de Fable B).
- **Piste B ├á instruire** : Flyout clic gauche tray (Fable B) puis, seulement si le remplacement mutuel des modes reste insupportable, s├®paration Pupitre / Atelier (Grok B) ; palette de commandes (Kimi B) en dernier.

---

## 4. Sp├®cifications consolid├®es (P0 + P1)

### P0-1 ÔÇö Statut vivant

- **├ëcrans concern├®s** : compact, ├®tendu (ligne sous la bande statut) ; Param├¿tres (ligne de pied, optionnelle au premier lot).
- **Workflow avant / apr├¿s** :
  - Avant : 1) l'app ├®crit un message dans `interface.status` ; 2) aucun widget ne le lit ; 3) l'utilisateur ne voit rien (scan, erreur, cycle ├®puis├®).
  - Apr├¿s : 1) l'app ├®crit le message ; 2) une ligne mono s'affiche sous la bande statut (t├®moin 7 px : muted = info, ambre = avertissement, oxide_label = erreur) ; 3) texte ├®lid├®, tooltip = message complet ; 4) auto-effacement apr├¿s quelques secondes sauf erreurs persistantes ; 5) hauteur 0 si vide (pas de surface morte).
- **Nouveaux composants** : une bande message d'une ligne (r├®utilise bande + t├®moin + capitale existants).
- **Wording** : messages existants enfin lus (aucune nouvelle valeur obligatoire). Cl├® nouvelle : `StatusLigne` (conteneur) ÔÇö ├ù6 langues.
- **M├®triques de succ├¿s** : pendant un scan, ┬½ Analyse des dossiersÔÇª ┬╗ est visible ; mpv absent produit un message lisible ; z├®ro question ┬½ pourquoi la rotation s'est arr├¬t├®e ┬╗ non r├®pondable ├á l'├®cran.

### P0-2 ÔÇö Revue rebranch├®e

- **├ëcrans concern├®s** : compact et ├®tendu (panneau repliable, ins├®r├® au-dessus des puits en ├®tendu, entre transport et puits en compact) ; Param├¿tres ÔåÆ Raccourcis (les deux lignes existantes cessent d'├¬tre des mensonges).
- **Workflow avant / apr├¿s** :
  - Avant : 1) Win+Maj+V ou B ; 2) ├®tat `review` pos├®, fen├¬tre parfois ├®largie [├Ç CONFIRMER] ; 3) rien ne s'affiche ; 4) l'utilisateur conclut ├á un bug.
  - Apr├¿s : 1) Win+Maj+V ou B ; 2) le panneau revue existant s'affiche (titres ┬½ Images en cours : ┬╗ / ┬½ Images pr├®c├®dentes : ┬╗) ; 3) par ├®cran : libell├® ├®lid├®, seeks **ÔêÆ10**/ÔêÆ1/+1/+10 (parit├® puits, ├®cart ┬º3-54 combl├®), Ouvrir, Bannir/D├®bannir, Corbeille ; 4) ┬½ Fermer la revue ┬╗ ou ├ëchap restaure la vue.
- **Nouveaux composants** : aucun (montage du module ├®crit, `revue.rs`).
- **Wording** : libell├®s revue existants r├®utilis├®s ; cl├® nouvelle : `SeekMoinsDixRevue` ÔÇö ├ù6.
- **M├®triques** : les deux hotkeys produisent un affichage en < 1 s ; plus aucun redimensionnement de fen├¬tre sans contenu.

### P0-3 ÔÇö Tray restaurateur

- **├ëcrans concern├®s** : tray (double-clic, item d'ouverture, Win+Maj+W) ; effets sur compact / ├®tendu / Param├¿tres.
- **Workflow avant / apr├¿s** :
  - Avant : 1) l'utilisateur r├¿gle un raccourci dans Param├¿tres ; 2) r├®flexe tray (double-clic) ; 3) Param├¿tres ferm├®s, compact forc├® ; 4) contexte perdu.
  - Apr├¿s : 1) double-clic tray ; 2) la fen├¬tre revient dans son **dernier mode** (compact, ├®tendu, ou Param├¿tres avec son onglet) ; 3) jamais ouverte ÔåÆ compact (comportement actuel conserv├®).
- **Nouveaux composants** : aucun (m├®morisation du dernier mode).
- **Wording** : item tray renomm├® `TrayAfficher` (┬½ Afficher ┬╗) ÔÇö ├ù6 ; cl├® orpheline `TrayOuvrirFenetre` r├®utilis├®e si s├®mantique ├®quivalente.
- **M├®triques** : z├®ro perte de page Param├¿tres ou de vue ├®tendue par action tray ; le Daily compact ne voit aucune diff├®rence.

### P0-4 ÔÇö Langue expos├®e

- **├ëcrans concern├®s** : Param├¿tres ÔåÆ G├®n├®ral, bande LANGUE (entre TH├êME et PROFIL).
- **Workflow avant / apr├¿s** :
  - Avant : 1) fermer l'app ; 2) ├®diter `config.json` ├á la main ; 3) relancer.
  - Apr├¿s : 1) Param├¿tres ÔåÆ G├®n├®ral ÔåÆ LANGUE ; 2) ComboBox texte (Fran├ºais, English, Portugu├¬s, Espa├▒ol, Óñ╣Óñ┐Óñ¿ÓÑìÓñªÓÑÇ, õ©¡µûç) ; 3) repeint imm├®diat + tray retext├® (m├®canique backend existante) ; 4) persist imm├®diat.
- **Nouveaux composants** : aucun (ComboBox existant ; la bande i18n ┬½ LANGUE ┬╗ orpheline est pos├®e).
- **Wording** : cl├® de bande existante r├®utilis├®e ; aucune nouvelle valeur (noms de langues auto-endonymes).
- **M├®triques** : changement de langue sans ├®dition de fichier ; les 6 langues atteignables en 3 clics.

### P0-5 ÔÇö Cycle ├®puis├® : message lu + issue en compact

- **├ëcrans concern├®s** : compact (statut vivant + action), ├®tendu (inchang├® : bouton du pied), tray (tooltip inchang├®).
- **Workflow avant / apr├¿s** :
  - Avant : 1) toutes les images vues ; 2) la rotation s'arr├¬te en silence ; 3) le Daily en 480 n'a ni message ni action ; 4) il doit d├®couvrir Vue ├®tendue puis un bouton weak.
  - Apr├¿s : 1) stock ├®puis├® ; 2) statut vivant ambre : ┬½ Toutes les images ont ├®t├® vues ┬╗ ; 3) action inline ┬½ Recommencer le cycle ┬╗ ├á c├┤t├® du message (m├¬me action que R├®initialiser le cycle, fonction 23) ; 4) seen vid├®, rotation repart.
- **Nouveaux composants** : bouton inline dans la bande message (ou chip cycle `vues/total` au pied, variante Grok si la bande message sature).
- **Wording** : `BtnRecommencerCycleInline` ÔÇö ├ù6 ; le message existant est r├®utilis├®.
- **M├®triques** : reprise du cycle en 1 clic depuis le compact ; z├®ro ├®cran noir inexpliqu├®.

### P1-1 ÔÇö Onglet Raccourcis

- **├ëcrans** : Param├¿tres, piste ├á 6 puces (G├®n├®ral ┬À Dossiers ┬À Favoris ┬À Bannis ┬À Raccourcis ┬À Avanc├®).
- **Workflow** : avant : scroller tout G├®n├®ral (aggrav├® si jetons d├®pli├®s) ÔåÆ capture. Apr├¿s : puce Raccourcis ÔåÆ 6 lignes directement. Contenu de capture inchang├® (frappe r├®elle, ├ëchap, conflit rouge, pas de cases modificateur, pas de reset ÔÇö C8).
- **Composants** : aucun nouveau (d├®placement de bande).
- **Wording** : `OngletRaccourcis` ÔÇö ├ù6.
- **M├®triques** : capture d'un raccourci en Ôëñ 3 clics depuis n'importe quelle vue ; G├®n├®ral ne scrolle presque plus.

### P1-2 ÔÇö Onglet Avanc├®

- **├ëcrans** : Param├¿tres ÔåÆ Avanc├® (bandes empil├®es) : SYNCHRONISATION (case hors_cloud, 71) ; HISTORIQUE (case m├®moire seule, 72, + confirmation in-place, cl├®s orphelines r├®utilis├®es) ; VID├ëO (bandeau int├®grit├® mpv, 82, lecture seule, 4 ├®tats + ┬½ pas encore v├®rifi├® ┬╗) ; DIAGNOSTIC (chemin de `diagnostic.log` [├Ç CONFIRMER chemin exact] + bouton ┬½ Ouvrir le fichier ┬╗, 81).
- **Workflow** : avant : fonctions 71/72/82 invisibles, atteignables uniquement en ├®ditant le JSON. Apr├¿s : Param├¿tres ÔåÆ Avanc├®, cases et bandeau ; 73 (couleurs de bandes) et 74 (intervalles de session) restent en config **document├®e** (d├®cision C6, r├®├®valuable).
- **Composants** : onglet + bandes (composants existants : case, bandeau, bouton_action).
- **Wording** : `OngletAvance`, `BandeSynchronisation`, `BandeHistoriqueAvance`, `BandeVideoAvance`, `BandeDiagnostic`, `BtnOuvrirDiagnostic` ÔÇö ├ù6 ; cl├®s orphelines r├®utilis├®es : hors_cloud, historique m├®moire + confirmation, `TitreIntegriteMpv`.
- **M├®triques** : plus aucune capacit├® persist├®e sans adresse **ou** sans d├®cision document├®e ; l'├®tat d'int├®grit├® mpv lisible avant le premier bug vid├®o.

### P1-3 ÔÇö Intervalle en ├®tendu

- **├ëcrans** : ├®tendu, pied bas en trois zones : INTERVALLE ┬▒ | R├®initialiser le cycle | Quitter. Compact inchang├®.
- **Workflow** : avant : en ├®tendu, r├®gler la cadence = basculer en compact, r├®gler, revenir. Apr├¿s : le m├¬me cadre INTERVALLE ┬▒ qu'en compact, au pied de l'├®tendu ; m├¬me donn├®e `interval_secs`, persist imm├®diat.
- **Composants** : aucun nouveau (duplication d'un contr├┤le existant).
- **Wording** : aucun nouveau (cl├® INTERVALLE existante).
- **M├®triques** : z├®ro bascule de vue pour la cadence ou le cycle ; les fonctions 9 et 23 existent dans les deux vues.

### P1-4 ÔÇö ├ëtat vide compl├®t├®

- **├ëcrans** : compact, ├®tat vide (0 dossier).
- **Workflow** : avant : AUCUNE SOURCE, pied amput├® (┬½ transport indisponible ┬╗, pas de Vue ├®tendue, pas d'intervalle) ; onboarding coinc├® en 480. Apr├¿s : 1) m├¬me ├®cran vide ; 2) pied complet : INTERVALLE ┬▒ (r├®glable avant la premi├¿re source), Vue ├®tendue, engrenage ; 3) paragraphe enrichi : X masque la fen├¬tre, Quitter vit dans le tray ; 4) le bouton Param├¿tres ouvre directement l'onglet Dossiers (deep-link Kimi).
- **Composants** : aucun nouveau.
- **Wording** : `AideEtatVideMasquer` (X Ôëá quitter), `EtatVideIntervalleHint` ÔÇö ├ù6.
- **M├®triques** : Vue ├®tendue atteignable d├¿s le premier lancement ; le d├®butant sait o├╣ est Quitter sans d├®couvrir le tray par hasard.

### P1-5 ÔÇö mpv visible

- **├ëcrans** : statut vivant (compact + ├®tendu) pour ┬½ mpv.exe introuvable ┬╗ et le recyclage ; Param├¿tres ÔåÆ Avanc├® pour l'int├®grit├® (coupl├® P1-2).
- **Workflow** : avant : vid├®os ignor├®es ┬½ par hasard ┬╗, v├®rification SHA silencieuse. Apr├¿s : message lisible au moment de l'├®chec + ├®tat permanent consultable ; vid├®o toujours lanc├®e (non bloquant, inchang├®).
- **Composants** : r├®utilise P0-1 et P1-2.
- **Wording** : `IntegriteMpvEtat` ÔÇö ├ù6 (cl├®s `TitreIntegriteMpv` existantes pos├®es).
- **M├®triques** : un utilisateur sans mpv.exe comprend en une session pourquoi ses vid├®os ne partent pas.

### P1-6 ÔÇö Dictionnaire wording

- **├ëcrans** : compact, ├®tendu, tray, Param├¿tres (libell├®s seulement, z├®ro layout).
- **Workflow** : avant : trois mots pour l'arr├¬t (┬½ Arr├¬ter ┬╗, ┬½ ├Ç L'ARR├èT ┬╗, ┬½ cycle arr├¬t├® ┬╗) ; ┬½ NOIR ┬╗ vs ┬½ ├ëcran noir / Quitter ┬╗ ; FR sans accents ; ┬½ Favoris ┬╗ ambigu (filtre vs playlist). Apr├¿s : r├¿gle ┬½ capitales = ├®tat, minuscules = action ┬╗ (Kimi) ; puits arr├¬t├® = ├Ç L'ARR├èT (r├®emploi de cl├®) ; tooltip NOIR = ┬½ ├ëcran noir (sans quitter) ┬╗ ; accents corrig├®s ; case PROFIL et item tray = ┬½ Jouer les favoris ┬╗, le filtre de table et l'onglet gardent ┬½ FAVORIS ┬╗.
- **Composants** : aucun.
- **Wording** : `TooltipEcranNoirSansQuitter`, `RotationSurFavoris` (ou `LibJouerFavoris`) ÔÇö ├ù6 ; valeurs corrig├®es re-livr├®es ├ù6 (┬½ Plusieurs vid├®os simultan├®es ┬╗, ┬½ d├®bannie ┬╗).
- **M├®triques** : un seul terme par ├®tat dans toute l'app ; plus aucun libell├® FR sans accent.

### P1-7 ÔÇö Hover CTA D├®marrer

- **├ëcrans** : compact + ├®tendu, transport.
- **Workflow** : avant : hover plat sur le clic le plus important du produit (historique de double-clic, ┬º11-17). Apr├¿s : jetons PRIMARY_HOVER / ACTIVE existants c├óbl├®s sur D├®marrer ; Arr├¬ter reste oxide.
- **Composants / wording** : aucun.
- **M├®triques** : retour visuel net au survol et au clic ; disparition des doubles-clics de doute [HYPOTH├êSE mesurable en session].

### P1-8 ÔÇö Confirmation ┬½ Tout supprimer ┬╗ sur rang├®e d├®di├®e

- **├ëcrans** : Param├¿tres ÔåÆ Dossiers, toolbar.
- **Workflow** : avant : la confirmation remplace Filtrer / Tout supprimer ÔÇö perte de rep├¿res au moment le plus destructif. Apr├¿s : la confirmation (Confirmer / Annuler) s'affiche sur une rang├®e d├®di├®e **sous** la toolbar ; Filtrer et le reste restent visibles ; esprit in-place conserv├® (pas de modale).
- **Composants** : une rang├®e conditionnelle.
- **Wording** : aucun nouveau (libell├®s de confirmation existants).
- **M├®triques** : la toolbar ne ┬½ saute ┬╗ plus pendant une confirmation.

---

## 5. Recommandation finale

Impl├®menter **A1** ÔÇö l'avis est unanime chez Grok, Fable et Kimi, et cette synth├¿se le confirme : l'ossature compact 480 / ├®tendu 760 / Param├¿tres / tray plat / puits M{n} est d├®j├á la bonne pour la station MAO. Ce qui casse n'est pas la g├®ographie mais le silence (statut mort), deux hotkeys mensong├¿res (revue), un cycle sans issue en 480 et un tray qui d├®truit le contexte. A1 r├®pare tout cela en rebranchant du code et des cl├®s i18n **d├®j├á ├®crits**, sans nouvelle fen├¬tre ni risque d'empreinte. Ordre de livraison : P0-1 statut vivant (il absorbe ├á lui seul le c┼ôur des trois A2), puis P0-2 revue, P0-3 tray restaurateur, P0-4 langue, P0-5 cycle, puis les P1 par lots ind├®pendants. Les A2 (wording, JOURNAL, tray riche, filtres EN COURS/PR├ëC├ëDENTES) deviennent des couches de finition compatibles, pas des pistes concurrentes. B (Flyout / Atelier / palette) reste l'horizon 0.17+ : n'y aller que si, une fois A1 v├®cu, le remplacement mutuel des trois modes g├¬ne encore ÔÇö et commencer alors par le Flyout au clic gauche, la seule id├®e B sans co├╗t de fen├¬trage prouv├® faible [├Ç CONFIRMER faisabilit├® eframe].
