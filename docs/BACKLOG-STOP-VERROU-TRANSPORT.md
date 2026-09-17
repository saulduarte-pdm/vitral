# Backlog — STOP rouge : verrou de l’interface (suivant relance)

**Statut :** en cours (implémenté, filet tests vert ; recette compacte + étendu sur l'exe release).  
**Date d'observation :** 2026-09-15.  
**Périmètre :** vue **compacte** (reproduit). Vue **étendue** : **non vérifiée** à la main, **même** `bande_transport` (`src/ui_bas/etendu.rs` appelle celui de `compact.rs`) — traiter comme **même bug** jusqu’à preuve contraire.

**Périmètre (à l'ouverture) :** *ne pas coder tant que le chantier n'est pas ouvert.* Cette fiche conserve le constat et la règle produit.

## Observation utilisateur

En **vue compacte**, rotation en cours : clic **STOP**.

Comportement correct à cet instant :

- les fonds **sonnent en fils** (couverture COM, écrans noirs) ;
- le bouton STOP passe **rouge** (oxyde) et reste **réactif**.

Puis clic **▶▶ suivant** :

- les **images réapparaissent** ;
- le défilement **reprend** (minuteur réarmé) ;
- on peut **pause / play**, **précédent**, encore suivant ;
- le bouton STOP reste **rouge** et continue de répondre.

Attendu : STOP rouge = **verrou**. Tant qu’il est armé, il n’a **pas de sens** si le transport et la rotation peuvent continuer derrière. C’est un maître d’arrêt, pas un simple filtre visuel.

## Classement

- Priorité : **haute** / contrat transport (incohérence d’état, pas un layout).
- Hors overlay bande statut, hors Paramètres compacte, hors tray seek +10, hors ACP `set_stop` déjà livré (le flag `ecran_noir` est posé ; le reste de l’UI ne le respecte pas).
- Ne pas fusionner avec « pause couplée au STOP » : le STOP **pause déjà** au premier clic (`set_stop` → `basculer_pause` si besoin). Ici c’est **sortir de pause + poser un lot** **sans** éteindre `ecran_noir`.
- Ne pas « réparer » en changeant seulement la couleur du bouton.

## Contexte code (lecture seule)

- Armement : `App::set_stop` / `action_stop` (`src/app_update/mod.rs`). `running` **reste vrai**. `ecran_noir = true`, pause couplée, `couvrir_ecrans_noir_reversible()`. Second clic STOP : `restaurer_apres_noir()` + sortie de pause.
- Décision ACP : `decider_set_stop` (`src/acp/stop.rs`) — ignore le transport.
- UI compacte / étendue : `bande_transport` (`src/ui_bas/compact.rs`). `add_enabled_ui(running, …)` englobe STOP **et** ◀◀ / pause / ▶▶. **Aucun** `!en_noir`. `en_noir` ne sert qu’au style du libellé STOP.
- ▶▶ : `App::action_next` (`src/app_media/actions.rs`) — `sortir_de_pause()`, `kill_all_videos()`, `apply_next()`, `rearm_timer()`. **Ne lit pas** `ecran_noir`. Donc pose un fond réel **par-dessus** le noir COM, relance le tick, tout en laissant STOP rouge.
- ◀◀ : `action_previous` — même schéma (`sortir_de_pause` + `apply_previous` + `rearm_timer`).
- Pause : `basculer_pause` reste cliquable sous STOP (dé-couple l’état pause du drapeau noir).
- Tray / raccourcis : `src/app_update/tray.rs` et `src/main.rs` appellent `action_next` / `action_previous` sans gate noir.
- Arrêter (`set_rotation_enabled(false)` / `executer_bascule`) remet déjà `ecran_noir = false` — pas le trou observé.
- Tests `tests_noir` : STOP on/off conserve le lot ; **aucun** test « suivant sous noir ».

## Décision produit (à trancher au chantier, pas maintenant)

**A (recommandé) :** tant que STOP est armé (`ecran_noir`), **seul STOP** (désarmer) et **Arrêter** (déjà prévu) changent l’état. ◀◀, pause, ▶▶, tick de rotation, tray et raccourcis suivant/précédent : **no-op** (UI grisée). ACP `rotation.advance` / `previous` / `set_paused` : même verrou (`precondition_failed` ou équivalent déjà dans le contrat). Reprise des fonds = **uniquement** second clic STOP (repose le lot conservé) ou Arrêter.

Pourquoi A : c’est le maître d’arrêt décrit à l’observation ; un bouton rouge réactif qui ne verrouille rien est une panne.

**B :** suivant / précédent sous STOP **éteint d’abord** le noir (comme un second clic STOP) **puis** avance. Moins surprenant pour un zap, mais STOP n’est plus un verrou.

**C :** suivant sous STOP **restaure** le lot courant sans avancer. Toujours un trou : le rouge ne bloque plus l’image.

Ne pas coder B ou C « en attendant ». Recette vue étendue + tray + hotkeys dans le même chantier.

**Puits (ban, seek, étoile) :** hors observation directe. Reco au chantier : **même verrou** que le transport (pas de pose de fond ni seek qui perceraient le noir), sauf décision contraire explicite.

## Critère d'acceptation (quand on le fera)

- Compacte, rotation on, STOP rouge : écrans noirs ; ▶▶ / ◀◀ / pause **inertes** (grisés) ; tick **ne pose pas** de nouveau lot ; STOP reste rouge.
- Second clic STOP : fonds du **lot conservé** ; STOP n’est plus rouge ; transport redevient actif.
- Arrêter pendant STOP rouge : noir levé, rotation arrêtée (comportement actuel conservé).
- Même recette en **étendu** (même bande). Tray + Win+Maj+N / P : no-op tant que rouge.
- Recette ACP (quand les caps existent) : advance/previous sous stop armé = échec, pas de pose.
- Recette concurrence humaine + agent : toujours **à planifier** (règle ACP), pas à improviser ici.

## Relance

Quand ce backlog passe en chantier : `action_next` / `action_previous` / tick (`minuterie`) / `bande_transport` / tray / raccourcis ; éventuellement `set_paused` et advance ACP. Relire `docs/UI.md` (Transport) et la spec STOP (`docs/superpowers/specs/2026-09-14-rotation-set-noir-design.md`). Ne pas toucher à `couvrir_ecrans_noir_reversible` sauf si un test montre que `apply_next` laisse un état COM incohérent après verrou.
