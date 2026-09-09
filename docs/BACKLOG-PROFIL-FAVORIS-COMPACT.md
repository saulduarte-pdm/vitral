# Backlog — Compacte : afficher « Favoris » quand « Jouer les favoris » est coché

**Statut :** **pas fait**, hors sprint.  
**Date d'observation :** 2026-09-07.  
**Périmètre :** *ne pas coder tant que le chantier n'est pas ouvert.* Cette fiche reste le constat terrain.  
**Vue :** **compacte uniquement.** L’étendu **ne change pas** (le vrai profil reste dans la synthèse).

## Observation utilisateur

Quand **Jouer les favoris** est coché, la rotation joue le profil virtuel Favoris, mais la bande statut **compacte** affiche encore le **vrai** profil (ex. Travail) à droite, derrière le libellé « Profil ».

Attendu **compacte** : le slot Profil montre **Favoris** (clé i18n déjà là : `TrKey::ProfilFavoris`), pas le nom du profil réel.

Attendu **étendu** : inchangé — la synthèse commence toujours par le profil réel (`Travail · N dossiers · …`).

Décoche « Jouer les favoris » : la compacte reprend le nom du profil réel.

## Classement

- Priorité : **basse** / cohérence d’affichage compacte.
- **Hors périmètre** du sprint cinq-entrées, des séparateurs ` · ` ([`BACKLOG-BANDE-STATUT-SEPARATEURS.md`](BACKLOG-BANDE-STATUT-SEPARATEURS.md)), de l’alignement étendu ([`BACKLOG-BANDE-STATUT-ALIGNEMENT.md`](BACKLOG-BANDE-STATUT-ALIGNEMENT.md)), des sursauts `ligne_message` ([`BACKLOG-LIGNE-MESSAGE-SURSAUTS.md`](BACKLOG-LIGNE-MESSAGE-SURSAUTS.md)).
- Ne pas fusionner. Ne pas toucher `etendu.rs` `bande_statut` pour *cet* écart. Ne pas changer `profil_actif` ni le tray.

## Contexte code (lecture seule)

- Compacte : `src/ui_bas/compact.rs` — `bande_statut`. Slot droite : `LabelProfil` + `profil_libelle` lu sur `config.profil_actif` **sans** regarder `config.favoris_actif`.
- Étendu : `src/ui_bas/etendu.rs` — `bande_statut`. Synthèse `{profil_libelle} · {n} dossiers · …` : même lecture du profil réel. **À laisser.**
- Le moteur sait déjà que Favoris est un profil virtuel : `historique::cle_courante(profil_actif, favoris_actif)` → `CleHistorique::Favoris`. Tray : `profil_specs` coche Favoris et **décoche** les profils réels (`src/tray/specs_profils.rs`). Paramètres : case `LibJouerFavoris`.
- Libellé à poser : `tr(lang, TrKey::ProfilFavoris)` (« Favoris » / « Favorites » / …). Pas `LibJouerFavoris` (« Jouer les favoris ») : trop long pour le slot 96 px.

## À faire ultérieurement

1. Dans `compact.rs` `bande_statut` seulement : si `favoris_actif`, `profil_libelle` = `ProfilFavoris` ; sinon le profil réel comme aujourd’hui.
2. Recette compacte : favoris coché → Profil **Favoris** ; décoché → nom réel. Recette étendu : le vrai profil **dans les deux cas**.
3. Tray, Paramètres, `profil_actif` persisté : sans régression.

## Critère d'acceptation (futur)

- Compacte + Jouer les favoris : à droite, `Profil` + **Favoris**.
- Compacte sans favoris : `Profil` + nom réel.
- Étendu : synthèse avec le profil réel, favoris ou non.
- Séparateurs compacte, alignement étendu, ligne message : sans régression.

## Relance

Quand ce backlog passe en chantier : `src/ui_bas/compact.rs` (`bande_statut`, `profil_libelle`). Relire `docs/UI.md` (bande statut). Ne pas ouvrir `etendu.rs` pour cet écart.
