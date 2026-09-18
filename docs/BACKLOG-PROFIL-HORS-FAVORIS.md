# Backlog — Profil (ou mode) : ne jouer que les images / vidéos hors favoris

**Statut :** code sur `feat/mode-hors-favoris` ; tests unitaires verts (`cargo test --locked --bin vitral` : 942). Recette ACP pipe **pas encore faite**.  
**Date d'observation :** 2026-09-18.  
**Branche :** `feat/mode-hors-favoris`.  
**Spec :** [`docs/superpowers/specs/2026-09-18-mode-hors-favoris-design.md`](superpowers/specs/2026-09-18-mode-hors-favoris-design.md).  
**Plan :** [`docs/superpowers/plans/2026-09-18-mode-hors-favoris.md`](superpowers/plans/2026-09-18-mode-hors-favoris.md).  
**Périmètre :** source de rotation. Demande produit : un **mode** analogue à « Jouer les favoris » qui passe **toutes** les images et vidéos **sauf** celles déjà en favoris.

## Observation utilisateur

On a déjà un mode **Favoris** (case « Jouer les favoris », profil virtuel) : la rotation ne joue que les médias marqués favoris.

Manque le **miroir** : parcourir le pool (dossiers / profil réel) en **excluant** les favoris — pour revoir ce qui n’est pas encore étoilé, ou pour ne pas retomber sur les mêmes.

Attendu (ressenti) : un profil / une case du type « Hors favoris » / « Tout sauf favoris ». Images **et** vidéos. Les favoris restent dans `State::favoris` ; ils ne sont juste **pas** dans cette playlist.

## Classement

- Priorité : **moyenne** / produit (nouveau filtre de source, pas un bug).
- **Hors** affichage compacte « Profil = Favoris » ([`BACKLOG-PROFIL-FAVORIS-COMPACT.md`](BACKLOG-PROFIL-FAVORIS-COMPACT.md), chantier clos).
- **Hors** rotation sans dossiers ([`BACKLOG-ROTATION-SANS-DOSSIERS.md`](BACKLOG-ROTATION-SANS-DOSSIERS.md)).
- Ne pas fusionner avec « Jouer les favoris » : c’est un **autre** filtre (exclusion, pas inclusion). Les deux ne peuvent pas être actifs ensemble.

## Contexte code (lecture seule)

- Mode actuel : `favoris_actif` → `favoris::source_playlist` (liste globale, pas le scan des racines).
- Playlist normale : scan des dossiers du profil réel, **sans** retirer les chemins déjà dans `State::favoris`.
- Historique / bande statut : `historique::cle_courante(profil_actif, favoris_actif)` et `CleHistorique::Favoris`. Un troisième état (hors favoris) n’existe pas.
- Tray : `profil_specs` coche Favoris et décoche les profils réels. ACP : `source.set_favorites_mode`.

## Décision produit (2026-09-18)

**A retenu.** Case **Hors favoris** (mutex avec **Jouer les favoris**). Playlist = scan du profil réel **moins** les chemins de `State::favoris`. Compacte : libellé dédié (clé i18n neuve). Dossiers vides ou tout déjà favori → même chrome « aucune source » que aujourd’hui.

**B écarté :** vrai profil persisté dans la liste des profils — trop lourd pour le même filtre. Pas un profil utilisateur nommé ; même mécanique que Favoris (mode).

## Critères d'acceptation (quand on le fera)

- Mode hors favoris : seuls les médias **non** favoris du profil réel défilent (img + vid).
- Un média étoilé **pendant** ce mode sort de la suite (ne revient pas au cycle suivant).
- Favoris et hors favoris : au plus **un** des deux.
- Décoche hors favoris : playlist complète du profil réel, y compris les favoris.
- Compacte / étendu / tray / ACP : libellé et état alignés (détail au chantier).
- Recette : pool mixte (favoris + non-favoris) ; vérifier qu’aucun chemin de `favoris` n’apparaît.

## Relance

Code sur `feat/mode-hors-favoris`. Recette agent : Vitral lancé, pipe `\\.\pipe\vitral-acp-v1` :

```json
{"protocol_version":1,"request_id":"h1","capability":"source.set_exclude_favorites_mode","params":{"enabled":true}}
```

Attendu : `applied`, `source.kind` = `exclude_favorites`. Pool mixte : aucun chemin de `favoris` dans la rotation. `source.set_favorites_mode` true ensuite coupe Hors favoris. Ne pas toucher au chantier compacte Favoris clos. `cle_courante` / `CleHistorique` inchangés.
