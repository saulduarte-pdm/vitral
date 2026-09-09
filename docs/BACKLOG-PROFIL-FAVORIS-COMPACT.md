# Backlog — Compacte : afficher « Favoris » quand « Jouer les favoris » est coché

**Statut :** **fait**. Chantier clos.  
**Date d'observation :** 2026-09-07.  
**Date de clôture :** 2026-09-09.  
**Périmètre :** compacte livrée (`d3129d2`). Cette fiche conserve le constat.  
**Vue :** **compacte uniquement.** L’étendu **ne change pas** (le vrai profil reste dans la synthèse).

## Résolution

Dans `compact.rs` `bande_statut`, `profil_libelle` suit `historique::cle_courante(profil_actif, favoris_actif)` : `CleHistorique::Favoris` → `tr(lang, TrKey::ProfilFavoris)` ; sinon le nom du profil réel. Slot 96 px et séparateurs ` · ` inchangés. `etendu.rs` non ouvert.

**Recette 2026-09-09 :** compacte, Jouer les favoris coché → Profil **Favoris** ; décoché → nom réel — **validée**. Synthèse étendue (profil réel dans les deux cas) : **à confirmer au prochain passage**. Tray / Paramètres / `profil_actif` persisté : hors changement.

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

- Compacte : `src/ui_bas/compact.rs` — `bande_statut`. Slot droite : `LabelProfil` + `profil_libelle` via `cle_courante` (`Favoris` si `favoris_actif`).
- Étendu : `src/ui_bas/etendu.rs` — `bande_statut`. Synthèse `{profil_libelle} · {n} dossiers · …` : même lecture du profil réel. **À laisser.**
- Le moteur sait déjà que Favoris est un profil virtuel : `historique::cle_courante(profil_actif, favoris_actif)` → `CleHistorique::Favoris`. Tray : `profil_specs` coche Favoris et **décoche** les profils réels (`src/tray/specs_profils.rs`). Paramètres : case `LibJouerFavoris`.
- Libellé à poser : `tr(lang, TrKey::ProfilFavoris)` (« Favoris » / « Favorites » / …). Pas `LibJouerFavoris` (« Jouer les favoris ») : trop long pour le slot 96 px.

## À faire ultérieurement

Livré (compacte). Reste : confirmer en étendu que la synthèse garde le profil réel, favoris coché ou non.

## Critères d'acceptation

- Compacte + Jouer les favoris : à droite, `Profil` + **Favoris** — **OK** (2026-09-09).
- Compacte sans favoris : `Profil` + nom réel — **OK** (2026-09-09).
- Étendu : synthèse avec le profil réel, favoris ou non — **à confirmer**.
- Séparateurs compacte, alignement étendu, ligne message : sans régression compacte observée.

## Relance

Chantier clos. Prochain passage : recette étendu seulement (ne pas rouvrir `compact.rs` pour cet écart).
