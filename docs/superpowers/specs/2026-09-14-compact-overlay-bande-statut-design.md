# Design : Overlay messages sur la bande statut (vue compacte)

Date : 2026-09-14. Décisions validées en session (approche **C**).

Antécédents : [`docs/archive/BACKLOG-LIGNE-MESSAGE-SURSAUTS.md`](../../archive/BACKLOG-LIGNE-MESSAGE-SURSAUTS.md) (fait 2026-09-09 : moins de messages AFFICHER, **hauteur 0** si rien de vivant) ; contrat [`docs/UI.md`](../../UI.md) § Ligne message. Le saut de fenêtre restait : tout AFFICHER encore vivant (panne, geste, cycle épuisé) ajoute une rangée et `compact_h` suit `bottom_used_h`.

## Objectif

La vue compacte est une télécommande à **châssis fixe** vis-à-vis des commentaires. Un message (erreur, vidéo illisible, résultat de geste, cycle épuisé) **remplace** temporairement le texte de la bande statut. La fenêtre ne s’agrandit ni ne se rétracte pour autant.

Les compteurs (EN LECTURE, N dossiers, vues/total, profil) bougent peu : les masquer le temps du TTL n’est pas un problème.

## Décisions validées

| Question | Décision |
|---|---|
| Approche | **C** — overlay dans la bande statut. Pas de hauteur morte sous la bande. Pas de case dans le pied Intervalle / Vue étendue. |
| Surface | **Vue compacte seulement.** Étendu : `ligne_message` inchangé (panneau central, fenêtre déjà à la zone de travail). |
| Pastille | **Conservée** : play / pause / arrêt (ou éteint si aucune source). Une seule LED, celle de la rotation. |
| Masqué | Libellé EN LECTURE / À L'ARRÊT / AUCUNE SOURCE, comptes dossiers · vues/total, slot Profil. |
| Lignes | **Une** ligne. Wrap interdit (ce serait un saut). Chemins coupés en fin ; infobulle = texte entier. Détail fichier : JOURNAL / `diagnostic.log`. |
| Qui AFFICHER | Inchangé (geste ou panne ; le reste journalise). Ce chantier ne rouvre pas l’inventaire `poser` vs `journaliser`. |
| TTL | Info **3 s**, avertissement **5 s**, erreur **8 s** (recette overlay : 6 / 10 / 15 trop longs). Épuisement : canal `cycle_epuise`, sans TTL, D5 (pas de bouton Recommencer en compact). |
| Percée | Inchangée : sous `cycle_epuise`, seule une `Erreur` TTL perce ; à expiration, le texte d’épuisement reprend dans la **même** bande. |

## Comportement

`compact::poser` **n’appelle plus** `ligne_message`. Aucun `SPACING_XS` + `ligne_statut` sous la bande.

`bande_statut` (compact) :

1. Lire `status.visible_a(maintenant)` et `cycle_epuise`, **même** prédicat `afficher_statut_vivant` qu’aujourd’hui.
2. S’il y a un overlay : `bande_surface` identique ; à gauche `temoin` rotation ; le reste = texte du message, encre selon le niveau (info : `weak_text_color` ; avertissement / épuisement : ambre + `text_color` ; erreur : `oxide_label` + `text_color`). Élision par la fin sur la largeur restante. `on_hover_text` = texte complet. Nom accessible `StatusLigne`.
3. Sinon : rendu idle actuel (libellé, comptes, profil).
4. Si un TTL court : `request_repaint_after(reste)` depuis la bande (aujourd’hui c’est `ligne_message` qui le fait).

Hauteur de la bande = hauteur de la rangée idle (LED + `libelle_capitale`). L’overlay **ne change pas** cette métrique : pas de wrap, pas de seconde LED, pas de padding extra. L’auto-size compact continue de suivre puits / revue / amorce / état vide ; **pas** un commentaire.

Console vide (aucun dossier) : même règle. S’il y a un message vivant, il masque « aucune source » ; la pastille éteinte reste.

## Fil

- `src/ui_bas/compact.rs` — `poser` : retirer `ligne_message`. `bande_statut` : branche overlay.
- `src/ui_bas/mod.rs` — extraire un helper pur du type « que peint-on ? » (`Idle` vs `Overlay { texte, encre }`) à partir de `visible_a` + `cycle_epuise` + `afficher_statut_vivant`, pour tester sans egui. `ligne_message` reste pour l’étendu.
- `src/ds/widgets.rs` — `ligne_statut` inchangé (étendu). Réutiliser l’élision existante (`elide_fin_px`) plutôt que dupliquer une politique.
- Docs d’implémentation : `docs/UI.md` (la compacte n’a plus de rangée sous la bande ; overlay décrit). Relance / note sur [`BACKLOG-LIGNE-MESSAGE-SURSAUTS.md`](../../archive/BACKLOG-LIGNE-MESSAGE-SURSAUTS.md) : le saut de hauteur compacte est clos par overlay, pas par une hauteur morte.

## États limites

- Deux messages : un seul vivant, comme aujourd’hui (le dernier `poser` gagne).
- Info sous `cycle_epuise` : pas d’overlay info ; texte d’épuisement.
- Erreur sous `cycle_epuise` : overlay erreur jusqu’au TTL, puis épuisement.
- Texte plus long que la bande (480 − marges − LED) : coupe en fin, infobulle complète.
- Message qui expire pendant que la fenêtre est au repos : `request_repaint_after` ramène la bande idle sans clic.
- Revue / amorce ouvertes : peuvent toujours changer `compact_h` ; hors contrat de ce chantier.

## Tests

Helper pur :

- pas de statut, pas d’épuisement → `Idle` ;
- Info / avertissement / erreur vivant, pas d’épuisement → `Overlay` du texte ;
- Info vivant + `cycle_epuise` → overlay texte d’épuisement (pas l’info) ;
- Erreur vivante + `cycle_epuise` → overlay erreur ;
- après TTL erreur + `cycle_epuise` → overlay épuisement.

Régression existante `afficher_statut_vivant` : garder.

Preuve manuelle compacte : rotation qui tourne, pas de saut quand une vidéo illisible / une erreur / un geste pose un statut ; la bande redevient EN LECTURE · dossiers · vues à l’expiration. Étendu : la rangée sous la bande statut **existe encore**.

## Hors périmètre

- Case LCD dans le pied, hauteur morte sous la bande, figer `COMPACT_W` / `compact_h`.
- Vue étendue, tray, pipe agent.
- Changer qui a le droit d’AFFICHER (relents « fond appliqué » : déjà journal ; si un reliquat `poser` existe, fiche à part).
- Wrap multi-ligne, deuxième LED, CTA d’épuisement en compact (D5).
- Sauts dus à la revue, l’amorce, ou le nombre de puits.

## Notes

Le contrat 2026-09-09 « ne pas réserver de hauteur morte sous la bande » est **conservé** : on n’ajoute pas de bandeau fantôme. On réutilise la bande déjà permanente.

Risque : pendant 3–8 s on ne lit plus le nombre de vues. Accepté (compteurs quasi stables ; le JOURNAL a l’historique).
