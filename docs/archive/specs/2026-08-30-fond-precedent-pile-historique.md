# Spec — Fond précédent : remonter la pile (5 fonds), pas un toggle −1

Date : 2026-08-30  
Statut : **implémenté** — comportement de session uniquement  
Branche : `feat/fond-precedent-pile-historique`  
Contrôle visé : **Fond précédent** uniquement (`◀◀` compact, item tray, `Win+Maj+P`)

## Constat

Fond précédent relit `previous_batch` : **un seul fond par écran**. Un second
appui **bascule** vers le lot d’origine, parce que ré-appliquer un précédent
ré-enregistre le fond affiché (`enregistrer_precedent`). Ce n’est pas une
remontée.

La pile `historique` (RAM, `HISTORIQUE_MAX = 5`, plus récent en tête) est
déjà poussée à chaque rotation. Le bouton ne s’en sert pas.

## Décision

Pendant **une exécution**, chaque appui sur Fond précédent pose le fond
**suivant dans la pile** (jusqu’à 5), sans bascule.

La persistance au Quitter **n’entre pas dans cette spec**. Quitter peut
oublier la pile ; ce n’est ni un objectif ni un interdit ici. On ne touche
pas à `historique_memoire` ni au format de `state.json`.

## Comportement cible

Même action partout (fenêtre, tray, raccourci). Un seul curseur de session,
tous écrans ensemble.

| Appui | Effet |
|---|---|
| 1er | fond −1 (tête de `historique`, ce que fait déjà le premier appui aujourd’hui) |
| 2e … 5e | fond −2 … −5 de **cette** session |
| 6e et suivants | **aucun changement** d’affichage ; message existant « Aucun fond précédent » |

Règles :

- Reculer **ne pousse pas** la pile. Sinon on recreuse le toggle −1.
- **Fond suivant** et le tick d’intervalle posent un **lot neuf** (rotation
  actuelle). Ils ne redescendent pas la pile comme un historique de navigateur.
  Le curseur de recul revient à zéro.
- Pile vide (rien encore tourné) : même message, rien n’est posé.
- Écran sans entrée à cet index (pile plus courte, écran noir) : cet écran
  est sauté ; si **tous** les écrans sont vides à cet index → message, stop.

Pause : inchangé (`sortir_de_pause` + réarmement du timer), pour laisser
un intervalle plein sur le fond restauré.

## Hors périmètre

| Exclu | Pourquoi |
|---|---|
| Seek `-1` / `-10` des puits | Recul **dans** la vidéo, pas de fond |
| Table / revue « précédentes » | Surface étendue ; `previous_batch` peut rester le lot de la dernière rotation |
| Profondeur > 5, profondeur configurable | `HISTORIQUE_MAX` inchangé |
| Survie au Quitter, option mémoire seule | Hors sujet produit pour ce geste |
| Curseur « avant » sur Fond suivant | Fond suivant = rotation, pas un redo |

## Architecture (session)

- Curseur `recul_index: usize` (RAM, pas persisté). `0` = on affiche le lot
  courant ; le prochain Fond précédent lit `historique[écran][recul_index]`.
- `action_previous` / `apply_previous` : si aucune entrée à cet index sur
  aucun écran utilisable → statut avertissement, return. Sinon poser ces
  chemins **sans** `enregistrer_precedent`, puis `recul_index += 1`.
- `apply_batch_on` (suivant, timer, démarrer) : `recul_index = 0`. La
  rotation pousse la pile comme aujourd’hui.
- `previous_batch` : plus la source du bouton. Inchangé pour la revue tant
  qu’on n’y touche pas.

Point d’attention : `apply_media_on` enregistre aujourd’hui le précédent à
chaque pose. Le recul doit poser le média **sans** cet enregistrement
(drapeau, ou chemin d’application dédié). C’est la condition pour ne pas
recréer le toggle.

## Tests

- Cinq rotations puis cinq Fond précédent : cinq chemins distincts, du plus
  récent au plus ancien ; le 6e appui ne change rien et pose l’avertissement.
- Pendant ces cinq reculs, `historique` **ne change pas** (longueur ni ordre).
- Après trois reculs, Fond suivant pose un lot **nouveau** ; `recul_index`
  vaut 0 ; le Fond précédent suivant relit la tête (le fond qu’on vient de
  quitter, poussé par la rotation).
- Pile vide → avertissement, pas de pose.
- Deux écrans : un appui recule **les deux** d’un cran (chacun sa pile).

## Liens code

- `src/app_media/lot.rs` — `apply_previous` (aujourd’hui `previous_batch` + toggle)
- `src/app_media/actions.rs` — `action_previous`
- `src/app_media/decisions.rs` — `HISTORIQUE_MAX`, `pousser_historique`
- `src/app_media/pose.rs` — `enregistrer_precedent` / `apply_media_on`
- `src/app_historique.rs` — pile RAM par écran
- Appels : `src/ui_bas/compact.rs`, `src/app_update/tray.rs`, `src/main.rs` (hotkey)
