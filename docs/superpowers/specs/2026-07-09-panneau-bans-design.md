# Spec — Panneau de gestion des bans

Date : 2026-07-09
Statut : approuve

## Contexte

La revue permet deja de bannir une image (ajout a `config.banned`, persiste via
`Config::save`). Il n'existe aucun moyen dans l'UI de voir la liste des bans ni
d'en retirer. Ce chantier ajoute un panneau dedie.

## Decisions validees (brainstorm 2026-07-09)

- Nouveau panneau dedie, distinct du panneau revue (approche B retenue contre :
  onglet dans la revue, section collapsible permanente).
- Bouton "Bans (N)" dans le header de la fenetre principale, N = `config.banned.len()`.
  Grise (disabled) quand N = 0. Clic = toggle ouverture/fermeture du panneau.
- Actions par item : Ouvrir, Debannir, Supprimer (corbeille).

## Structure et donnees

- `App` gagne un champ `show_bans: bool` (meme pattern que le champ existant
  `review: Option<ReviewKind>` pour la revue).
- Aucune nouvelle donnee persistee : le panneau lit directement `config.banned`
  (`Vec<PathBuf>` deja persiste dans `config.json`).

## Comportement

- Liste triee alphabetique insensible a la casse sur le chemin complet.
- Par item : nom de fichier elide avec la constante `ds::tokens::ELIDE_BAN`
  (42 caracteres), tooltip avec le chemin complet, trois boutons.
- Ouvrir : appel a `shellops::open_in_viewer`, aucun effet d'etat.
- Debannir : retire le chemin de `config.banned`, sauvegarde la config via
  `Config::save`, rafraichit la playlist. L'image redevient eligible si non vue.
- Supprimer : envoie le fichier a la corbeille via `shellops::recycle`, retire AUSSI
  le chemin de `config.banned` (un ban vers un fichier disparu est un fantome),
  sauvegarde + refresh.
- Fichier banni introuvable sur disque : l'item reste liste (le ban est une donnee
  de config, pas un etat du disque) ; Ouvrir echoue silencieusement, comme dans la
  revue.
- Scroll borne via `ds::layouts::bounded_scroll` avec la hauteur plafond
  `ds::tokens::SCROLL_BAN_H` (130.0 px). Fermeture par re-clic sur le bouton header.

## Tests

- Extraire une fonction pure de retrait (signature proposee :
  `fn remove_ban(banned: &mut Vec<PathBuf>, path: &Path)`) ; tests :
  retrait d'un chemin present, chemin absent (no-op), insensibilite a la casse.
- Test du tri de la liste affichee (fonction pure separee du rendu).
- Suite complete verte, `cargo fmt` + `cargo clippy` sans warning.
- Pas de test UI egui (non pratique dans ce projet) : verification manuelle du
  panneau apres implementation.

## Hors scope

- Debannissement en masse, recherche/filtre dans la liste, miniatures.
