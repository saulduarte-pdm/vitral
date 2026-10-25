# Design : mode Hors favoris

Date : 2026-09-18. Décisions validées en session (produit **A**, historique **A**).

Antécédent : [`docs/archive/BACKLOG-PROFIL-HORS-FAVORIS.md`](../../archive/BACKLOG-PROFIL-HORS-FAVORIS.md). Patron mode Favoris : `Config::favoris_actif`, `App::basculer_favoris`, `refresh::calculer_avec`, tray `CibleProfil::Favoris`, ACP `source.set_favorites_mode`.

Branche : `feat/mode-hors-favoris` depuis `origin/main`. Pas de commit sur `main`. Ne pas rouvrir le chantier compacte Favoris clos.

## Objectif

Un **mode de source** mutex avec « Jouer les favoris » : la rotation parcourt le scan du **profil réel** en **excluant** les chemins de `State::favoris` (images et vidéos). Ce n’est pas un profil persisté dans `config.profils`.

## Décisions validées

| Question | Décision |
|---|---|
| Forme produit | Case **Hors favoris**, même mécanique que Favoris (mode), pas un vrai profil nommé. |
| Persist | `Config::hors_favoris_actif: bool`, défaut `false`, `#[serde(default)]`. Config ancienne sans la clé → `false`. |
| Mutex | Au plus un des deux modes. Cocher l’un décoche l’autre. `basculer_profil` coupe les deux. JSON invalide (les deux vrais) : au `load`, garder Favoris et forcer `hors_favoris_actif = false`. |
| Playlist | Branche scan actuelle + filtre `!favoris.contains(p)` (après banned / illisibles). `seen` **appliqué** (contrairement au mode Favoris). |
| Historique | **A** — même `CleHistorique::Profil` que le profil réel. Pas de 3ᵉ clé persistée. Compacte : libellé dédié si `hors_favoris_actif`. |
| Étendu | Nom du profil réel inchangé (comme Favoris). Compteurs = pool filtré via `folder_images`. |
| Tray | 3ᵉ cible `CibleProfil::HorsFavoris`. Cochage exclusif réel / Favoris / Hors favoris. |
| ACP | `source.set_exclude_favorites_mode` `{enabled: bool}`, cas d’usage unique `App::basculer_hors_favoris`, I/O hors `acp/`. Projection `source.kind`: `exclude_favorites`. |
| Étoile pendant le mode | `basculer_favori` appelle `refresh()` si `hors_favoris_actif` (Ajouter **et** Retirer). Le fond courant reste ; le média ne revient pas au cycle suivant. |
| Vide | Total 0 après filtre → même chrome `StatutAucuneImage` (pas de 3ᵉ phrase « aucun hors favoris »). |

## Hors périmètre

- Chantier compacte Favoris clos (`BACKLOG-PROFIL-FAVORIS-COMPACT.md`).
- Rotation sans dossiers.
- Recette concurrence humain + ACP : close 2026-09-21 (règle `acp-recettes.mdc`).
- Changer `cle_courante` / `CleHistorique`.

## Preuve dépôt (pourquoi ce n’est pas un 2ᵉ `source_playlist`)

`favoris::source_playlist` **ignore le scan** et **ignore `seen`**. Hors favoris est l’inverse : scan des racines du profil, puis exclusion. Le filtre vit dans `refresh::calculer_avec` (branche `else`), pas dans une playlist globale.

`App::basculer_favori` aujourd’hui **ne refresh pas** : annotation pure. Le critère « étoilé pendant le mode → sort de la suite » exige un `refresh()` **seulement** si `hors_favoris_actif`.
