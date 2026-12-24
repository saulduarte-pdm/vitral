# Backlog — Profil (ou mode) : ne jouer que les images / vidéos hors favoris

**Statut :** **fait**. Chantier clos.  
**Date d'observation :** 2026-09-18.  
**Date de clôture :** 2026-09-18.  
**Branche :** `feat/mode-hors-favoris` ([PR #26](https://github.com/saulduarte-pdm/vitral/pull/26)).  
**Spec :** [`docs/archive/superpowers/specs/2026-09-18-mode-hors-favoris-design.md`](superpowers/specs/2026-09-18-mode-hors-favoris-design.md).  
**Plan :** [`docs/archive/superpowers/plans/2026-09-18-mode-hors-favoris.md`](superpowers/plans/2026-09-18-mode-hors-favoris.md).  
**Périmètre :** source de rotation. Mode analogue à « Jouer les favoris » qui passe **toutes** les images et vidéos **sauf** celles déjà en favoris.

## Résolution

`Config::hors_favoris_actif` (mutex avec `favoris_actif`). Playlist = scan du profil réel moins `State::favoris`. Compacte : `TrKey::ProfilHorsFavoris`. Tray : `CibleProfil::HorsFavoris`. ACP : `source.set_exclude_favorites_mode`. Historique : même `CleHistorique::Profil` que le profil réel. Étendu : nom du profil réel inchangé.

**Recette 2026-09-18 :** humaine **OK** ; ACP pipe **OK** (`source.set_exclude_favorites_mode` → `applied`, `source.kind` = `exclude_favorites` ; 2ᵉ appel `already_in_desired_state`). Recette concurrence humain + ACP : **close** 2026-09-21.

## Observation utilisateur

On a déjà un mode **Favoris** (case « Jouer les favoris », profil virtuel) : la rotation ne joue que les médias marqués favoris.

Manque le **miroir** : parcourir le pool (dossiers / profil réel) en **excluant** les favoris — pour revoir ce qui n’est pas encore étoilé, ou pour ne pas retomber sur les mêmes.

Attendu (ressenti) : un profil / une case du type « Hors favoris » / « Tout sauf favoris ». Images **et** vidéos. Les favoris restent dans `State::favoris` ; ils ne sont juste **pas** dans cette playlist.

## Classement

- Priorité : **moyenne** / produit (nouveau filtre de source, pas un bug).
- **Hors** affichage compacte « Profil = Favoris » ([`BACKLOG-PROFIL-FAVORIS-COMPACT.md`](BACKLOG-PROFIL-FAVORIS-COMPACT.md), chantier clos).
- **Hors** rotation sans dossiers ([`BACKLOG-ROTATION-SANS-DOSSIERS.md`](BACKLOG-ROTATION-SANS-DOSSIERS.md)).
- Ne pas fusionner avec « Jouer les favoris » : c’est un **autre** filtre (exclusion, pas inclusion). Les deux ne peuvent pas être actifs ensemble.

## Contexte code (lecture seule, constat d’ouverture)

- Mode Favoris : `favoris_actif` → `favoris::source_playlist` (liste globale, pas le scan des racines).
- Playlist normale (avant ce chantier) : scan des dossiers du profil réel, **sans** retirer les chemins déjà dans `State::favoris`.
- Historique : `cle_courante` / `CleHistorique::Favoris` inchangés (vues partagées avec le profil réel).

## Décision produit (2026-09-18)

**A retenu.** Case **Hors favoris** (mutex avec **Jouer les favoris**). Playlist = scan du profil réel **moins** les chemins de `State::favoris`. Compacte : libellé dédié (clé i18n neuve). Dossiers vides ou tout déjà favori → même chrome « aucune source » que aujourd’hui.

**B écarté :** vrai profil persisté dans la liste des profils — trop lourd pour le même filtre. Pas un profil utilisateur nommé ; même mécanique que Favoris (mode).

## Critères d'acceptation

- Mode hors favoris : seuls les médias **non** favoris du profil réel défilent (img + vid). — **OK** (2026-09-18)
- Un média étoilé **pendant** ce mode sort de la suite (ne revient pas au cycle suivant). — **OK** (2026-09-18)
- Favoris et hors favoris : au plus **un** des deux. — **OK** (2026-09-18)
- Décoche hors favoris : playlist complète du profil réel, y compris les favoris. — **OK** (2026-09-18)
- Compacte / étendu / tray / ACP : état aligné (étendu = nom du profil réel). — **OK** (2026-09-18, clics + pipe)
- Recette : pool mixte ; aucun chemin de `favoris` dans la rotation. — **OK** (2026-09-18)

## Relance

Chantier clos. Ne pas rouvrir pour ce mode. Recette concurrence humain + ACP : **close** 2026-09-21 (règle `acp-recettes.mdc`).
