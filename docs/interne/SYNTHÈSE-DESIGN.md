# SYNTHÈSE-DESIGN.md — Meilleures idées des 3 audits

| Métadonnée | Valeur |
|---|---|
| Date | 2026-08-29 |
| Sources | `docs/DESIGN.md` (constat live, 87 fonctions, 13 sections) ; `GROK-AUDIT-REDESIGN.md` (Grok 4.6) ; `FABL-AUDIT-REDESIGN.md` (Fable 5) ; `KIMI-AUDIT-REDESIGN.md` (Kimi K3) |
| Règles | 100 % des 87 fonctions conservées (orphelines et config-seules incluses). App Windows 11 native, contrainte MAO (tray, pas d'Alt-Tab, X = masquer, zéro décodage image en RAM, disque silencieux). Zéro code. i18n : tout nouveau libellé prévu en 6 langues (FR · EN · PT · ES · HI · ZH — noms de clés seulement). |
| Convergence majeure | Les trois audits recommandent **A1** en premier et identifient les mêmes quatre plaies : statut muet, revue fantôme, langue inaccessible, tray destructeur de contexte. |

---

## 1. Top 10 des idées (tous modèles)

| # | Nom court | Problème adressé (réf. DESIGN.md §11) | Modèle(s) | Impact | Effort | Risque / dépendance |
|---|---|---|---|---|---|---|
| 1 | **Statut vivant** — une ligne qui lit enfin `interface.status` (compact + étendu, teinte par sévérité, auto-effacement, hauteur 0 si vide) | §11-1 (barre de statut morte) : scan, cycle épuisé, mpv, erreurs corbeille, « Aucun fond précédent » invisibles | Grok + Fable + Kimi | **P0** | Faible | Aucun. Réutilise des messages déjà écrits. Préalable à presque tout le reste (mpv, cycle, favoris vides). |
| 2 | **Revue rebranchée** — Win+Maj+V/B affichent réellement le panneau (fonctions 51–54), avec parité seek −10 | §11-2 (revue hotkeys sans écran) : deux raccourcis publicisés qui ne font rien | Grok + Fable + Kimi (modalités divergentes, voir §2) | **P0** | Moyen | Choix de modalité (panneau `revue.rs` vs filtres de table). L'élargissement fantôme de la fenêtre [À CONFIRMER] doit cesser dans tous les cas. |
| 3 | **Tray restaurateur** — ouvrir depuis le tray (double-clic, item, Win+Maj+W) restaure la **dernière surface** au lieu de forcer le compact et fermer Paramètres | §11-11 (show_from_tray destructif) | Grok (A1) + Fable (A1) + Kimi (A1) | **P0** | Faible | Cas « jamais ouverte » → compact (comportement actuel). Les trois A2 gardent le force-compact : contradiction tranchée en §2. |
| 4 | **Langue exposée** — bande LANGUE dans Paramètres → Général (fonction 70, sélecteur et clés i18n déjà écrits) | §11-3 (sélecteur de langue orphelin) : changer de langue = éditer un JSON | Grok + Fable + Kimi | **P0** | Faible | Forme du contrôle (drapeaux existants vs ComboBox texte) : voir §2. Tray déjà retexté côté backend. |
| 5 | **Cycle épuisé avec issue en compact** — message « Toutes les images ont été vues » enfin lu + action Réinitialiser le cycle accessible en 480 (chip cycle Grok / bouton inline Fable / menu ⋯ Kimi) | §11-5 (reset seulement étendu) + §11-1 (message invisible) | Grok + Fable + Kimi | **P0/P1** | Faible | Dépend de l'idée 1 (le message passe par le statut vivant). Forme du déclencheur à trancher (voir §2). |
| 6 | **Onglet Raccourcis dédié** — les 6 lignes de capture sortent du fond du scroll de Général (livre la spec 2026-08-29 lot 3) | §11-7 (raccourcis au fond de Général) | Grok (5 onglets) + Fable (6) + Kimi (6) | **P1** | Faible | Aucun. Contenu inchangé (capture, Échap, conflit rouge). |
| 7 | **Onglet Avancé** — adresse pour les config-seules : hors_cloud (71), historique mémoire (72) + confirmation, intégrité mpv (82), diagnostic.log (81, bouton Ouvrir) ; 73/74 selon décision §2 | §11-8 (capacités config sans UI) : fonctions persistées inexposées, i18n prête | Grok (bande AVANCÉ) + Fable (onglet) + Kimi (onglet) | **P1** | Moyen | Périmètre exact 73/74 contesté (voir §2). Intervalles de session (74) : durées des presets [INCONNU] dans le briefing. |
| 8 | **Intervalle en étendu** — le réglage de cadence (fonction 9) existe dans les deux vues, plus seulement en compact | §11-5 (intervalle et reset selon la vue) | Grok (A1) + Fable (A1) + Kimi (A1) | **P1** | Faible | Les A2 de Grok et Fable gardent compact-only : contradiction tranchée en §2. Place au pied étendu (3 zones). |
| 9 | **État vide complété** — le pied vide (0 dossier) gagne Vue étendue, l'intervalle, et un texte qui explique que X ne quitte pas | §11-15 (état vide sans Vue étendue) + §11-12 (Quitter absent du compact, à expliquer) | Grok + Fable + Kimi (variantes) | **P1** | Faible | Grok A2 assume de ne pas ajouter Vue étendue au vide — minoritaire. Kimi ajoute le deep-link Paramètres → onglet Dossiers. |
| 10 | **Dictionnaire wording + accents FR** — un seul vocabulaire : « cycle arrêté » → À L'ARRÊT, tooltip NOIR précisé (« Écran noir, sans quitter »), « Plusieurs vidéos simultanées », « débannie », case Favoris relibellée « Jouer les favoris » (lever l'ambiguïté filtre / playlist) | §11-16 (incohérences wording) + P1-7 des audits (double notion Favoris) | Grok + Fable + Kimi (cœur des trois A2) | **P1** | Faible | Re-livraison des valeurs corrigées en 6 langues. Kimi propose la règle « capitales = état, minuscules = action ». |

**Idées fortes hors top 10** (reprises en P2, §3) : puces EN COURS / PRÉCÉDENTES dans l'historique (Grok A2, Fable A2) ; puce JOURNAL horodaté (Fable A2) ; tray riche avec sous-menus par écran M{n} (Fable A2, Kimi B) ; corbeille dans les puits (Fable A1 — contesté) ; hover CTA Démarrer via PRIMARY_HOVER (les trois) ; confirmation « Tout supprimer » sur rangée dédiée (Fable, Kimi B) ; seeks re-colorés en neutre (Fable A2, Kimi A2) ; Flyout au clic gauche tray (Fable B) ; palette de commandes (Kimi B) ; deux fenêtres Pupitre / Atelier (Grok B, Fable B).

---

## 2. Consensus et contradictions

### Consensus fort (≥ 2 audits, ici les 3 sauf mention)

| Idée | Qui | Note |
|---|---|---|
| Statut vivant (lecture d'`interface.status`) | 3/3, dans **toutes** leurs propositions | Le fix central unanime. Fable le formule en bande message, Kimi en « statut vivant », Grok en ligne 2 de la bande statut — même composant. |
| Rebrancher la revue (51–54) + parité seek −10 | 3/3 | Modalité divergente (voir contradictions). |
| Exposer la langue (70) | 3/3 | Emplacement Général consensuel (le tray de Fable A2 est une variante additionnelle). |
| Tray restaurateur (dernier mode) | 3/3 en A1 | Leurs A2 gardent le force-compact « documenté » — mais les trois **recommandent A1**. |
| Onglet Raccourcis | 3/3 en A1 | 5ᵉ ou 6ᵉ puce selon le sort d'Avancé. |
| Ré-exposer hors_cloud (71) et intégrité mpv (82) | 3/3 | 82 en lecture seule, non bloquant, clés `TitreIntegriteMpv` prêtes. |
| Intervalle aussi en étendu | 3/3 en A1 | — |
| Reset cycle atteignable en compact | 3/3 | Chip (Grok), bouton inline dans le message (Fable), menu ⋯ (Kimi). |
| État vide : ajouter Vue étendue au pied | Grok A1 + Fable + Kimi | — |
| Corrections wording / accents FR | 3/3 | — |
| Hover CTA Démarrer avec les jetons PRIMARY_HOVER existants | 3/3 | Historique de double-clic (§11-17). |
| Tray **plat conservé** pour le premier chantier | 3/3 en A1 | Le tray riche est une évolution (Fable A2, Kimi B), pas un prérequis. |
| Pas d'undo in-app, Corbeille Windows = filet | 3/3 | Décision commune explicite. |
| Recommandation finale = A1 | 3/3 | Unanime. |

### Contradictions et arbitrages

| # | Contradiction | Positions | Recommandation |
|---|---|---|---|
| C1 | **Modalité de la revue** : monter le panneau `revue.rs` existant (Fable A1, Kimi A1, Grok A1 en bande étendue) **vs** la dissoudre en filtres de table EN COURS / PRÉCÉDENTES sans panneau (Grok A2, Fable A2) | Panneau = code déjà écrit, marche en compact ; filtres = zéro surface nouvelle mais force la bascule en étendu depuis le 480 | **Monter le panneau existant** (consensus A1, moindre delta, fonctionne dans les deux vues). Les puces EN COURS / PRÉCÉDENTES restent une simplification possible en P2 — si elles sont adoptées plus tard, `revue.rs` pourra être retiré à ce moment-là. |
| C2 | **show_from_tray** : restaurer le dernier mode (3× A1) vs conserver le force-compact documenté (3× A2, « le Daily veut le compact ») | — | **Restaurer le dernier mode.** C'est un P0 dans les trois audits et leur reco unanime ; le Daily qui n'ouvre que le compact ne verra aucune différence, le power user cesse de perdre sa page Paramètres. |
| C3 | **Corbeille dans les puits** : oui (Fable A1, groupe ~232 px [HYPOTHÈSE largeur]) vs non (Grok A1 « Daily non destructif fichier », Kimi A1 « puits saturé à 480 ») | 1 contre 2 | **Non en premier lot.** Le ban couvre le geste quotidien ; la corbeille reste en table / Bannis / revue (qui, rebranchée, la ramène près du compact). À réévaluer en P2 si la demande émerge. |
| C4 | **Onglets Paramètres** : 5 (Grok — Avancé en bande repliée dans Général) vs 6 (Fable, Kimi — Avancé en onglet) vs 4 (les A2) | — | **6 onglets** (Général · Dossiers · Favoris · Bannis · Raccourcis · Avancé). Deux contre un, et l'onglet évite d'allonger le scroll de Général que l'idée 6 vient justement de raccourcir. |
| C5 | **Forme du sélecteur de langue** : drapeaux stitch existants (Grok, Kimi) vs ComboBox texte « Français / English / … » (Fable — « pas d'ambiguïté drapeau/langue ») | — | **ComboBox texte.** Un drapeau ≠ une langue (PT, ES, HI, ZH multi-pays) ; le combo est déjà un composant live (profils, tri) ; les textures stitch restent inutilisées sans coût. |
| C6 | **Config-seules 73 (couleurs de bandes) et 74 (intervalles de session)** : tout exposer (Fable A1, Grok A1) vs laisser 74 en config car effet [INCONNU] (Kimi A1) vs tout laisser (Grok A2, Kimi A2) | — | **Exposer 71, 72, 81, 82 ; laisser 73 et 74 en config documentée** pour le premier chantier. Kimi a raison : exposer un combo de presets dont les durées et l'effet sont [INCONNU] dans le briefing serait pire que l'absence. Décision explicite ≠ oubli (exigence de DESIGN.md §12-1). |
| C7 | **Tray plat vs tray riche** (sous-menus par écran M{n} : seek, ban, favori — Fable A2, Kimi B ; conforme au README) vs menu plat conservé (Grok : « menu court = contrainte DAW », README à corriger) | — | **Tray plat conservé, README aligné sur le code** (P2 doc). Le tray riche est la meilleure idée « régie sans fenêtre » mais dépend de trous du briefing ([À CONFIRMER] états enabled fins des items) ; à instruire en P2. |
| C8 | **Bouton « Réinitialiser les raccourcis »** : réintroduire (Kimi, en hypothèse) vs ne pas ramener en silence (Grok — retrait volontaire spec 2026-08-29 lot 1) | — | **Ne pas réintroduire** sans décision produit explicite : le retrait est documenté comme volontaire. À re-décider séparément, pas en catimini dans un lot UI. |
| C9 | **Rupture B** : deux fenêtres Pupitre/Atelier avec Alt-Tab pour l'Atelier (Grok B), Flyout clic-gauche + Atelier à rail (Fable B), fenêtre unique 640 à rail + palette + tray riche (Kimi B) | Trois visions incompatibles entre elles | **Aucune en premier chantier** (unanime chez les trois). La plus prometteuse à instruire ensuite : le **Flyout au clic gauche** de Fable (le clic gauche tray est aujourd'hui inerte — surface gagnée sans rien casser), sous réserve [À CONFIRMER] faisabilité eframe (borderless, fermeture au clic extérieur). |

---

## 3. Plan d'action priorisé

### P0 — à faire en premier (répare ce qui ment ou reste muet, sans rien déplacer)

| # | Item | Pourquoi d'abord |
|---|---|---|
| P0-1 | **Statut vivant** (idée 1) | Neutralise une dizaine de fonctions déjà écrites (5, 13, 15, 59, 83…). Préalable des items P0-4, P1-4, P1-5. Le plus petit delta pour le plus gros gain perçu (unanime). |
| P0-2 | **Revue rebranchée** (idée 2, modalité C1 : panneau existant, seek −10 ajouté) | Deux des six raccourcis globaux sont aujourd'hui des mensonges publicisés dans Paramètres. Code déjà écrit. |
| P0-3 | **Tray restaurateur** (idée 3, arbitrage C2) | Le geste le plus fréquent du produit détruit le travail en cours. Changement de comportement minuscule. |
| P0-4 | **Langue exposée** (idée 4, arbitrage C5 : ComboBox texte, bande LANGUE dans Général) | Investissement i18n 6 langues déjà fait, zéro accès. Effort quasi nul. |
| P0-5 | **Cycle épuisé : message lu + reset en compact** (idée 5) | Le Daily vit en 480 ; quand le stock est vu, l'app s'arrête sans explication ni issue. S'appuie sur P0-1. |

### P1 — ensuite (rééquilibrage et adresses)

| # | Item |
|---|---|
| P1-1 | **Onglet Raccourcis** (idée 6) — sort les 6 lignes du scroll de Général ; pas de bouton reset (C8). |
| P1-2 | **Onglet Avancé** (idée 7, arbitrage C6) — hors_cloud, historique mémoire + confirmation, intégrité mpv lecture seule, diagnostic.log + Ouvrir ; 73/74 restent config documentée. |
| P1-3 | **Intervalle en étendu** (idée 8) — pied bas à trois zones : INTERVALLE ± \| Réinitialiser le cycle \| Quitter. |
| P1-4 | **État vide complété** (idée 9) — Vue étendue + intervalle au pied vide ; texte « X masque, Quitter vit dans le tray » ; deep-link Paramètres → onglet Dossiers. |
| P1-5 | **mpv visible** — « mpv.exe introuvable » et recyclage relayés par le statut vivant ; bandeau intégrité dans Avancé (couplé à P1-2). |
| P1-6 | **Dictionnaire wording + accents** (idée 10) — À L'ARRÊT unifié, tooltip NOIR, accents FR, « Jouer les favoris ». |
| P1-7 | **Hover CTA Démarrer** — câbler PRIMARY_HOVER / ACTIVE existants (consensus 3/3, §11-17). |
| P1-8 | **Confirmation « Tout supprimer » sur rangée dédiée** — la toolbar (Filtrer) reste visible pendant l'action destructive (Fable A1, Kimi B). |

### P2 — plus tard (le reste, par familles)

- **Historique enrichi** : puces EN COURS / PRÉCÉDENTES (Grok A2, Fable A2 — peut alors remplacer le panneau revue, décision C1 bis) ; puce JOURNAL horodaté (Fable A2) ; « Effacer l'historique » (clés orphelines, Kimi).
- **Tray riche** : sous-menus par écran M{n} (seek, ban, favori, Ouvrir — Fable A2, Kimi B), tooltip enrichi (profil + dernier message) ; dépend de [À CONFIRMER] états des items tray.
- **Couleur** : seeks re-colorés en neutre, sable/cyan réservés au type média (Fable A2, Kimi A2) ; trancher les deux échelles typo de `tokens.rs`.
- **Compact** : corbeille dans les puits (C3, à réévaluer) ; menu ⋯ de pied (Kimi) si le pied sature.
- **Doc & dette** : README aligné sur le tray plat (C7) ; retrait des modules dead une fois la revue tranchée (§11-19) ; remplacement du `.truncate()` de la table par l'élision gauche (§11-18) ; contraste toolbar « Ajouter un dossier » en thème Papier [À CONFIRMER].
- **Identité** : titre « Vitral » dans l'en-tête (repris du dead_code Bahnschrift ou du Flyout de Fable B).
- **Piste B à instruire** : Flyout clic gauche tray (Fable B) puis, seulement si le remplacement mutuel des modes reste insupportable, séparation Pupitre / Atelier (Grok B) ; palette de commandes (Kimi B) en dernier.

---

## 4. Spécifications consolidées (P0 + P1)

### P0-1 — Statut vivant

- **Écrans concernés** : compact, étendu (ligne sous la bande statut) ; Paramètres (ligne de pied, optionnelle au premier lot).
- **Workflow avant / après** :
  - Avant : 1) l'app écrit un message dans `interface.status` ; 2) aucun widget ne le lit ; 3) l'utilisateur ne voit rien (scan, erreur, cycle épuisé).
  - Après : 1) l'app écrit le message ; 2) une ligne mono s'affiche sous la bande statut (témoin 7 px : muted = info, ambre = avertissement, oxide_label = erreur) ; 3) texte élidé, tooltip = message complet ; 4) auto-effacement après quelques secondes sauf erreurs persistantes ; 5) hauteur 0 si vide (pas de surface morte).
- **Nouveaux composants** : une bande message d'une ligne (réutilise bande + témoin + capitale existants).
- **Wording** : messages existants enfin lus (aucune nouvelle valeur obligatoire). Clé nouvelle : `StatusLigne` (conteneur) — ×6 langues.
- **Métriques de succès** : pendant un scan, « Analyse des dossiers… » est visible ; mpv absent produit un message lisible ; zéro question « pourquoi la rotation s'est arrêtée » non répondable à l'écran.

### P0-2 — Revue rebranchée

- **Écrans concernés** : compact et étendu (panneau repliable, inséré au-dessus des puits en étendu, entre transport et puits en compact) ; Paramètres → Raccourcis (les deux lignes existantes cessent d'être des mensonges).
- **Workflow avant / après** :
  - Avant : 1) Win+Maj+V ou B ; 2) état `review` posé, fenêtre parfois élargie [À CONFIRMER] ; 3) rien ne s'affiche ; 4) l'utilisateur conclut à un bug.
  - Après : 1) Win+Maj+V ou B ; 2) le panneau revue existant s'affiche (titres « Images en cours : » / « Images précédentes : ») ; 3) par écran : libellé élidé, seeks **−10**/−1/+1/+10 (parité puits, écart §3-54 comblé), Ouvrir, Bannir/Débannir, Corbeille ; 4) « Fermer la revue » ou Échap restaure la vue.
- **Nouveaux composants** : aucun (montage du module écrit, `revue.rs`).
- **Wording** : libellés revue existants réutilisés ; clé nouvelle : `SeekMoinsDixRevue` — ×6.
- **Métriques** : les deux hotkeys produisent un affichage en < 1 s ; plus aucun redimensionnement de fenêtre sans contenu.

### P0-3 — Tray restaurateur

- **Écrans concernés** : tray (double-clic, item d'ouverture, Win+Maj+W) ; effets sur compact / étendu / Paramètres.
- **Workflow avant / après** :
  - Avant : 1) l'utilisateur règle un raccourci dans Paramètres ; 2) réflexe tray (double-clic) ; 3) Paramètres fermés, compact forcé ; 4) contexte perdu.
  - Après : 1) double-clic tray ; 2) la fenêtre revient dans son **dernier mode** (compact, étendu, ou Paramètres avec son onglet) ; 3) jamais ouverte → compact (comportement actuel conservé).
- **Nouveaux composants** : aucun (mémorisation du dernier mode).
- **Wording** : item tray renommé `TrayAfficher` (« Afficher ») — ×6 ; clé orpheline `TrayOuvrirFenetre` réutilisée si sémantique équivalente.
- **Métriques** : zéro perte de page Paramètres ou de vue étendue par action tray ; le Daily compact ne voit aucune différence.

### P0-4 — Langue exposée

- **Écrans concernés** : Paramètres → Général, bande LANGUE (entre THÈME et PROFIL).
- **Workflow avant / après** :
  - Avant : 1) fermer l'app ; 2) éditer `config.json` à la main ; 3) relancer.
  - Après : 1) Paramètres → Général → LANGUE ; 2) ComboBox texte (Français, English, Português, Español, हिन्दी, 中文) ; 3) repeint immédiat + tray retexté (mécanique backend existante) ; 4) persist immédiat.
- **Nouveaux composants** : aucun (ComboBox existant ; la bande i18n « LANGUE » orpheline est posée).
- **Wording** : clé de bande existante réutilisée ; aucune nouvelle valeur (noms de langues auto-endonymes).
- **Métriques** : changement de langue sans édition de fichier ; les 6 langues atteignables en 3 clics.

### P0-5 — Cycle épuisé : message lu + issue en compact

- **Écrans concernés** : compact (statut vivant + action), étendu (inchangé : bouton du pied), tray (tooltip inchangé).
- **Workflow avant / après** :
  - Avant : 1) toutes les images vues ; 2) la rotation s'arrête en silence ; 3) le Daily en 480 n'a ni message ni action ; 4) il doit découvrir Vue étendue puis un bouton weak.
  - Après : 1) stock épuisé ; 2) statut vivant ambre : « Toutes les images ont été vues » ; 3) action inline « Recommencer le cycle » à côté du message (même action que Réinitialiser le cycle, fonction 23) ; 4) seen vidé, rotation repart.
- **Nouveaux composants** : bouton inline dans la bande message (ou chip cycle `vues/total` au pied, variante Grok si la bande message sature).
- **Wording** : `BtnRecommencerCycleInline` — ×6 ; le message existant est réutilisé.
- **Métriques** : reprise du cycle en 1 clic depuis le compact ; zéro écran noir inexpliqué.

### P1-1 — Onglet Raccourcis

- **Écrans** : Paramètres, piste à 6 puces (Général · Dossiers · Favoris · Bannis · Raccourcis · Avancé).
- **Workflow** : avant : scroller tout Général (aggravé si jetons dépliés) → capture. Après : puce Raccourcis → 6 lignes directement. Contenu de capture inchangé (frappe réelle, Échap, conflit rouge, pas de cases modificateur, pas de reset — C8).
- **Composants** : aucun nouveau (déplacement de bande).
- **Wording** : `OngletRaccourcis` — ×6.
- **Métriques** : capture d'un raccourci en ≤ 3 clics depuis n'importe quelle vue ; Général ne scrolle presque plus.

### P1-2 — Onglet Avancé

- **Écrans** : Paramètres → Avancé (bandes empilées) : SYNCHRONISATION (case hors_cloud, 71) ; HISTORIQUE (case mémoire seule, 72, + confirmation in-place, clés orphelines réutilisées) ; VIDÉO (bandeau intégrité mpv, 82, lecture seule, 4 états + « pas encore vérifié ») ; DIAGNOSTIC (chemin de `diagnostic.log` [À CONFIRMER chemin exact] + bouton « Ouvrir le fichier », 81).
- **Workflow** : avant : fonctions 71/72/82 invisibles, atteignables uniquement en éditant le JSON. Après : Paramètres → Avancé, cases et bandeau ; 73 (couleurs de bandes) et 74 (intervalles de session) restent en config **documentée** (décision C6, réévaluable).
- **Composants** : onglet + bandes (composants existants : case, bandeau, bouton_action).
- **Wording** : `OngletAvance`, `BandeSynchronisation`, `BandeHistoriqueAvance`, `BandeVideoAvance`, `BandeDiagnostic`, `BtnOuvrirDiagnostic` — ×6 ; clés orphelines réutilisées : hors_cloud, historique mémoire + confirmation, `TitreIntegriteMpv`.
- **Métriques** : plus aucune capacité persistée sans adresse **ou** sans décision documentée ; l'état d'intégrité mpv lisible avant le premier bug vidéo.

### P1-3 — Intervalle en étendu

- **Écrans** : étendu, pied bas en trois zones : INTERVALLE ± | Réinitialiser le cycle | Quitter. Compact inchangé.
- **Workflow** : avant : en étendu, régler la cadence = basculer en compact, régler, revenir. Après : le même cadre INTERVALLE ± qu'en compact, au pied de l'étendu ; même donnée `interval_secs`, persist immédiat.
- **Composants** : aucun nouveau (duplication d'un contrôle existant).
- **Wording** : aucun nouveau (clé INTERVALLE existante).
- **Métriques** : zéro bascule de vue pour la cadence ou le cycle ; les fonctions 9 et 23 existent dans les deux vues.

### P1-4 — État vide complété

- **Écrans** : compact, état vide (0 dossier).
- **Workflow** : avant : AUCUNE SOURCE, pied amputé (« transport indisponible », pas de Vue étendue, pas d'intervalle) ; onboarding coincé en 480. Après : 1) même écran vide ; 2) pied complet : INTERVALLE ± (réglable avant la première source), Vue étendue, engrenage ; 3) paragraphe enrichi : X masque la fenêtre, Quitter vit dans le tray ; 4) le bouton Paramètres ouvre directement l'onglet Dossiers (deep-link Kimi).
- **Composants** : aucun nouveau.
- **Wording** : `AideEtatVideMasquer` (X ≠ quitter), `EtatVideIntervalleHint` — ×6.
- **Métriques** : Vue étendue atteignable dès le premier lancement ; le débutant sait où est Quitter sans découvrir le tray par hasard.

### P1-5 — mpv visible

- **Écrans** : statut vivant (compact + étendu) pour « mpv.exe introuvable » et le recyclage ; Paramètres → Avancé pour l'intégrité (couplé P1-2).
- **Workflow** : avant : vidéos ignorées « par hasard », vérification SHA silencieuse. Après : message lisible au moment de l'échec + état permanent consultable ; vidéo toujours lancée (non bloquant, inchangé).
- **Composants** : réutilise P0-1 et P1-2.
- **Wording** : `IntegriteMpvEtat` — ×6 (clés `TitreIntegriteMpv` existantes posées).
- **Métriques** : un utilisateur sans mpv.exe comprend en une session pourquoi ses vidéos ne partent pas.

### P1-6 — Dictionnaire wording

- **Écrans** : compact, étendu, tray, Paramètres (libellés seulement, zéro layout).
- **Workflow** : avant : trois mots pour l'arrêt (« Arrêter », « À L'ARRÊT », « cycle arrêté ») ; « NOIR » vs « Écran noir / Quitter » ; FR sans accents ; « Favoris » ambigu (filtre vs playlist). Après : règle « capitales = état, minuscules = action » (Kimi) ; puits arrêté = À L'ARRÊT (réemploi de clé) ; tooltip NOIR = « Écran noir (sans quitter) » ; accents corrigés ; case PROFIL et item tray = « Jouer les favoris », le filtre de table et l'onglet gardent « FAVORIS ».
- **Composants** : aucun.
- **Wording** : `TooltipEcranNoirSansQuitter`, `RotationSurFavoris` (ou `LibJouerFavoris`) — ×6 ; valeurs corrigées re-livrées ×6 (« Plusieurs vidéos simultanées », « débannie »).
- **Métriques** : un seul terme par état dans toute l'app ; plus aucun libellé FR sans accent.

### P1-7 — Hover CTA Démarrer

- **Écrans** : compact + étendu, transport.
- **Workflow** : avant : hover plat sur le clic le plus important du produit (historique de double-clic, §11-17). Après : jetons PRIMARY_HOVER / ACTIVE existants câblés sur Démarrer ; Arrêter reste oxide.
- **Composants / wording** : aucun.
- **Métriques** : retour visuel net au survol et au clic ; disparition des doubles-clics de doute [HYPOTHÈSE mesurable en session].

### P1-8 — Confirmation « Tout supprimer » sur rangée dédiée

- **Écrans** : Paramètres → Dossiers, toolbar.
- **Workflow** : avant : la confirmation remplace Filtrer / Tout supprimer — perte de repères au moment le plus destructif. Après : la confirmation (Confirmer / Annuler) s'affiche sur une rangée dédiée **sous** la toolbar ; Filtrer et le reste restent visibles ; esprit in-place conservé (pas de modale).
- **Composants** : une rangée conditionnelle.
- **Wording** : aucun nouveau (libellés de confirmation existants).
- **Métriques** : la toolbar ne « saute » plus pendant une confirmation.

---

## 5. Recommandation finale

Implémenter **A1** — l'avis est unanime chez Grok, Fable et Kimi, et cette synthèse le confirme : l'ossature compact 480 / étendu 760 / Paramètres / tray plat / puits M{n} est déjà la bonne pour la station MAO. Ce qui casse n'est pas la géographie mais le silence (statut mort), deux hotkeys mensongères (revue), un cycle sans issue en 480 et un tray qui détruit le contexte. A1 répare tout cela en rebranchant du code et des clés i18n **déjà écrits**, sans nouvelle fenêtre ni risque d'empreinte. Ordre de livraison : P0-1 statut vivant (il absorbe à lui seul le cœur des trois A2), puis P0-2 revue, P0-3 tray restaurateur, P0-4 langue, P0-5 cycle, puis les P1 par lots indépendants. Les A2 (wording, JOURNAL, tray riche, filtres EN COURS/PRÉCÉDENTES) deviennent des couches de finition compatibles, pas des pistes concurrentes. B (Flyout / Atelier / palette) reste l'horizon 0.17+ : n'y aller que si, une fois A1 vécu, le remplacement mutuel des trois modes gêne encore — et commencer alors par le Flyout au clic gauche, la seule idée B sans coût de fenêtrage prouvé faible [À CONFIRMER faisabilité eframe].
