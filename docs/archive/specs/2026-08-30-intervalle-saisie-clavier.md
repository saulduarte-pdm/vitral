# Idée — Saisir l'intervalle au clavier (clic sur le chiffre)

Date : 2026-08-30  
Statut : **livré** (2026-09-07) via [`2026-09-07-intervalle-saisie-clavier.md`](../../specs/2026-09-07-intervalle-saisie-clavier.md).  
Spec d'implémentation : [`2026-09-07-intervalle-saisie-clavier.md`](../../specs/2026-09-07-intervalle-saisie-clavier.md).

## Constat terrain (2026-08-30)

Le plancher d'intervalle est passé de 5 s à **1 s** (boutons ±). C'est
acceptable pour le Daily. Aller d'une valeur haute (ex. 300 s) jusqu'à 1 s
reste pénible : il n'y a que + et −, pas de frappe.

Demande utilisateur : **cliquer le chiffre** (`N s`) pour taper la valeur au
clavier. Plus tard, pas dans le lot P1-3.

## Comportement cible (quand on l'ouvrira)

- Compact et étendu : même donnée `interval_secs`, même contrôle.
- Clic sur la valeur → champ éditable ; Entrée ou perte de focus = persist ;
  valeur < 1 s clampée à `MIN_INTERVAL_SECS` (aujourd'hui 1).
- Échap annule la saisie (même esprit que la capture de raccourci).
- Les ± restent : réglage fin sans quitter la souris.

## Déjà dans le code (mort)

`App::largeur_champ_intervalle` et le champ d'édition à perte de focus
existent encore dans `src/ui.rs`, marqués `dead_code` (ancienne carte /
Paramètres). Réemployer plutôt que recréer, **si** le pied actuel est encore
là à ce moment-là.

## Périmètre

| Inclus plus tard | Exclu maintenant |
|---|---|
| Clic sur le chiffre, saisie clavier, clamp, persist | Changer le plancher 1 s |
| Compact + étendu (une seule donnée) | Presets de session (74), toujours config / Avancé selon C6 |

## Dépendance

Le pied INTERVALLE ± a survécu à la refonte (2026-09-07). La spec
`2026-09-07-intervalle-saisie-clavier.md` s'y accroche. Ne plus réévaluer
comme si le widget allait disparaître.
