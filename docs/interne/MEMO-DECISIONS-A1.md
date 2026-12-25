# Mémo décisionnel — Redesign A1 (écarts et décisions restantes)

A1 n’est plus à recoder. P0/P1 et C1–C9 restent. Ce mémo tranche ce qui est encore ouvert, en 10–15 min. Sources : analyse Grok, `CHANGELOG.md` `[Non publié]`, `PLAN-A1.md`.

## Décisions tranchées (D1–D5)

Toutes tranchées. Aucune n'est plus ouverte. Les combinaisons citées sont celles lues dans `%APPDATA%\Vitral\config.json` (voir l'encadré de `DOC-RECETTE-A1.md`), pas les défauts README.

### D1 — Revue (`shift+control+KeyR` / `shift+KeyZ`) fenêtre masquée — **tranché (A)**

- **Contexte.** Les hotkeys posent la revue **sans** `show_from_tray`. La fenêtre reste masquée ; le panneau n'est vu qu'au prochain affichage (et la revue est fermée au masquage, donc l'état peut être perdu).
- **Décision.** **(A) garder l'état invisible, pas de `show_from_tray`.** Priorité au non-vol de focus DAW.
- **Conséquence.** Aucun patch. La recette doit noter le comportement, pas le compter comme un échec. Ligne de doc : « revue déclenchée fenêtre masquée ne montre pas la fenêtre ».

### D2 — Revue depuis Paramètres — **tranché (A)**

- **Contexte.** `mise_en_page` dessine Paramètres ; `review_needed_w` reste `None`. L'état revue est posé mais **invisible** jusqu'à fermeture de Paramètres.
- **Décision.** **(A) accepter l'état invisible.** La combo « ne fait rien de visible » le temps des Paramètres.
- **Conséquence.** Aucun patch. Ni (B) fermeture de Paramètres (détruirait le travail sur un onglet), ni (C) ignorer la combo.

### D3 — Ligne de statut dans Paramètres — **tranché (A)**

- **Contexte.** Optionnelle dès P0-1. Absente. Compact et étendu ont la ligne.
- **Décision.** **(A) ne pas livrer.** Hors A1.
- **Conséquence.** Aucun patch. (B) aurait rouvert une surface P0 hors consensus.

### D4 — Saisie clavier d'intervalle et proportions compacte multi-DPI — **tranché (A)**

- **Contexte.** Specs `docs/archive/specs/2026-08-30-intervalle-saisie-clavier.md` et `docs/archive/specs/2026-08-30-vue-compacte-proportions-multi-ecran.md`. Backlog. Plancher intervalle **1 s** (écart volontaire, pas 5 s) déjà livré.
- **Décision.** **(A) hors A1.**
- **Conséquence.** Aucun effet sur le verdict A1. Noter un étirement DPI en recette sans bloquer.

### D5 — Message en vue compacte — **tranché (B), implémenté**

- **Contexte.** Retour testeur : hors message d'erreur et revue en cours, aucun affichage de message souhaité en vue compacte. Le CTA ambre « cycle épuisé » violait cette règle.
- **Décision.** **(B) retirer le CTA ambre du compact.** **Implémenté en session 1** (commit « Patch A1 - Retirer CTA compact », `d5e6d85`).
- **Conséquence.** **En compact, la seule sortie de cycle épuisé est désormais le bouton « Réinitialiser le cycle » du pied étendu — conforme à D5, mais oblige un aller-retour de vue.** Accepté en l'état pour A1 ; une sortie compacte non textuelle reste un sujet P2 si le besoin revient.

## Écarts code identifiés

D1–D5 sont tranchées : la plupart de ces écarts sont désormais **acceptés**, pas à patcher. Pas de nouveau lot P0/P1/P2.

- **Focus manquant sur `shift+KeyZ` (revue précédentes).** `shift+control+KeyR` envoie `ViewportCommand::Focus` ; `shift+KeyZ` non. **[HYPOTHÈSE]** `shift+KeyZ` n’amène pas la fenêtre au-dessus d’une DAW. **Seul écart encore à vérifier en recette** : comparer les deux combos fenêtre visible, DAW au premier plan. Patch probable : même `Focus`, si le produit veut la parité.
- **Revue masquée.** Pas de `show_from_tray`. **Accepté par D1 (A).** Pas de patch.
- **Revue sous Paramètres.** État posé, panneau non dessiné. **Accepté par D2 (A).** Pas de patch.
- **Statut × cycle épuisé × mpv — hypothèse de masquage INVALIDÉE.** L'ancienne formulation supposait qu'une `Erreur` mpv soit masquée par `cycle_epuise`. Vérification code : `cycle_epuise` n'est levé qu'après `refresh()` (`main.rs:632`), jamais pendant une rotation normale (`apply_batch_on`). Les deux états ne se rencontrent donc pas dans le scénario redouté : **l'hypothèse de masquage est invalidée**, pas de patch. Le vrai écart est **E1** : la ligne ambre est absente en rotation normale (constaté en recette — « y pas de ligne ambre mais les features sont ok »).
- **Revue fermée au masquage.** Volontaire (lot périmé + largeur). Pas un bug. `review_needed_w` reset avant rendu ; élargissement seulement si panneau dessiné.
- **Seek −10.** Revue et puits partagent `etats_ligne_ecran` / `LabelMoins10m`. Écart historique comblé ; vérifier en recette, pas un chantier nouveau.
- **Travail non commité au départ** (`lot.rs`, `app_update/mod.rs`, specs 2026-08-30). **[HYPOTHÈSE]** hors redesign. Ne pas l’inclure dans le verdict A1.

Hors écarts : `show_from_tray` restaure compact / étendu / Paramètres+onglet ; sans mémoire → compact. `interface.status` : Info 6 s, avertissement 10 s, erreur persistante. Tray plat. 73/74 absents de l’UI (C6).

## Consigné sans coder (report P2 ou accepté)

Pointé en recette, aucune ligne de code à écrire dans A1.

- **Pied absent à 0 dossier.** **Accepté par le testeur** (« ça me va au final »). Le pied de contrôle facon compact reste une idée ouverte, pas une demande.
- **Raccourcis in-app non paramétrables** (Échap, seeks −10 / −1 / +1 / +10). **Report P2.** Seuls les 6 hotkeys globaux sont configurables aujourd'hui.
- **Personnalisation des polices** (choix ou police custom). **Report P2.**
- **Tri antichronologique bannis / historique** (dernier élément en haut). **Report P2.**
- **Sortie du mode favoris : 2 images consommées immédiatement**, comme si leur temps s'était écoulé en arrière-plan. **À investiguer, hors A1.** **[HYPOTHÈSE]** ticks accumulés pendant le mode favoris et rejoués à la sortie — non vérifié.
- **Tri alphabétique des dossiers** à confirmer en recette (note testeur), pas un écart consigné.

## Hors A1 explicite

- **P2** (attendre) : Historique EN COURS/PRÉCÉDENTES, JOURNAL, tray riche, corbeille puits, seeks neutres, Flyout, palette, Pupitre/Atelier, titre « Vitral » en-tête, contrastes toolbar Papier.
- Saisie intervalle au clavier ; DPI mixte / proportions compacte.
- Ligne de statut dans Paramètres (D3 = A, tranché : ne pas livrer).
- Reset raccourcis (C8). Couleurs de bandes / intervalles de session en UI (73/74, C6). Piste B (C9).
- Ne pas relancer P0/P1. Ne pas toucher le périmètre A1 déjà livré.
