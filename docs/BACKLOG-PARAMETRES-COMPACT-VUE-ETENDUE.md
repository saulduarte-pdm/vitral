# Backlog — Paramètres depuis la compacte : « Vue étendue » laisse un Retour géant

**Statut :** en cours.  
**Date d'observation :** 2026-09-14.  
**Périmètre :** page Paramètres ouverte depuis la **vue compacte**, bouton **Vue étendue** du bandeau haut (à côté de Retour). Pas le pied compact, pas l’engrenage.

## Observation utilisateur

Depuis la **vue compacte** : engrenage **Paramètres**. Sur la page Paramètres, ne **pas** cliquer Retour : cliquer **Vue étendue**.

Résultat (avant correctif) : on **reste** sur Paramètres (même onglets, même contenu). Le bouton **Retour** prend **toute la largeur** et le bouton **Vue étendue** **disparaît**.

Attendu : quitter Paramètres et arriver en **vue étendue** (console), pas rester sur Paramètres avec un chrome cassé.

## Classement

- Priorité : **moyenne** / navigation (layout, pas un bug de rotation).
- Hors sprint cinq-entrées, hors overlay bande statut compacte, hors tray.
- Ne pas fusionner avec un chantier « gabarit Paramètres 760 » : la largeur Paramètres depuis le compact est **voulue** (`PARAMS_MIN_W` même depuis compact). Ici c’est le **bandeau** + le **mode** `compact` pendant `show_settings`.

## Contexte code

- Bandeau : `poser_retour` dans `src/ui_parametres/mod.rs`. Si `config.compact` : Retour + Vue étendue à **demi-largeur**. Sinon : Retour seul à `ui.available_width()` (`BTN_H_MD`).
- Clic Vue étendue : `action_basculer_vue(false)` (`src/main.rs`) — pose `config.compact = false`, ferme Paramètres (`show_settings = false`), `persist()`, reset auto-size / ancrage tray.
- Fermer Paramètres seul : `action_fermer_parametres` (`src/app_update/fenetre.rs`) — ne change pas `compact`.
- Gabarit : Paramètres = déjà largeur / hauteur étendues, y compris ouverts depuis compact (`largeur_fenetre_console`, `fenetre_en_gabarit_etendu` dans `src/ds/tokens.rs`).

## Décision produit

**A :** le bouton **Vue étendue** sur Paramètres compacte **ferme** Paramètres **et** passe en vue étendue (`show_settings = false` + `compact = false`). Aligné sur le libellé.

**B** (non retenu) : rester sur Paramètres, bandeau étendu à deux boutons.

## Critère d'acceptation

- Compacte → Paramètres → **Vue étendue** : console **étendue** (table session, puits, pied), **plus** la page Paramètres, **plus** de Retour pleine largeur.
- Compacte → Paramètres → **Retour** : compacte inchangée.
- Étendu → Paramètres → Retour : étendu inchangé. Pas de bouton Vue étendue dans ce bandeau (voulu tant qu’on n’ouvre pas B).
- Recette : clic Vue étendue **sans** clic Retour ; DPI / 2 écrans si le gabarit bouge.

## Relance

`poser_retour`, `action_basculer_vue`, `action_fermer_parametres`. Relire `docs/UI.md` (Modes + Navigation). Ne pas toucher au pied compact (`ui_bas/pied.rs`) : le même `action_basculer_vue(false)` ferme Paramètres s’ils étaient ouverts (no-op sinon).
