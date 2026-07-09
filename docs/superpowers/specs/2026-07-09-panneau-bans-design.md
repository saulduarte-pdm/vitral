# Spec — Gestion des bans dans la section Bannissements

Date : 2026-07-09
Statut : recadre

## Historique

- 2026-07-09 : version initiale (panneau dedie, bouton header, champ show_bans).
- 2026-07-09 : recadrage apres decouverte de la section existante ; le panneau dedie est abandonne.

## Contexte

La section repliable "Bannissements (N)" existe DEJA dans src/main.rs (~lignes 822-851).
Elle affiche la liste scrollable des bans et propose un bouton "Debannir" fonctionnel
(persist + refresh). Ce chantier se limite a completer cette section existante :
- ajout des boutons Ouvrir et Supprimer par item,
- tri alphabetique insensible a la casse de l'affichage.

Aucun nouveau panneau dedie, aucun bouton header "Bans (N)", aucun champ show_bans.

## Decisions validees

- Liste triee alphabetique insensible a la casse sur le chemin complet.
- Par item : nom de fichier elide avec la constante `ds::tokens::ELIDE_BAN`
  (42 caracteres), tooltip avec le chemin complet, trois boutons.
- Ouvrir : appel a `shellops::open_in_viewer`, aucun effet d'etat.
- Debannir : comportement existant inchange (retire de config.banned, sauvegarde, refresh).
- Supprimer : envoie le fichier a la corbeille via `shellops::recycle`, retire AUSSI
  le chemin de `config.banned` (un ban vers un fichier disparu est un fantome),
  sauvegarde + refresh. Si recycle echoue, message dans self.status ; le ban n'est PAS
  retire.
- Fichier banni introuvable sur disque : l'item reste liste ; Ouvrir echoue
  silencieusement, comme dans la revue.
- PIEGE : la liste affichee est triee mais config.banned reste en ordre d'insertion.
  Toute action (Debannir, Supprimer) cible l'index REEL dans config.banned, pas
  l'index d'affichage. La fonction de tri renvoie des indices originaux.

## Structure et donnees

- Aucun nouveau champ dans App ni dans Config.
- Aucune nouvelle donnee persistee.
- Fonction pure `ordre_bans(banned: &[PathBuf]) -> Vec<usize>` ajoutee dans
  src/folders.rs (meme module que ordre_dossiers).

## Tests

- Tri : ordre alphabetique insensible a la casse, liste vide, indices corrects.
- Suite complete verte, `cargo fmt --check` + `cargo clippy -- -D warnings` propres.
- Pas de test UI egui (non pratique dans ce projet).

## Hors scope

- Debannissement en masse, recherche/filtre dans la liste, miniatures.
