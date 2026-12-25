# Index du backlog Vitral

Point d’entrée unique pour les fiches `docs/archive/BACKLOG-*.md`.  
Dernière mise à jour : **2026-12-24** (interface Moderne fusionnée, PR #42, essai à deux écrans à faire).

Spec historique priorisée (soldée) : [`specs/2026-07-02-backlog.md`](archive/specs/2026-07-02-backlog.md).

---

## Ouvert — par priorité produit

### V2 — interface Moderne

| Fiche | Sujet | Reprise |
|--------|--------|---------|
| [`BACKLOG-INTERFACE-MODERNE-V2.md`](archive/BACKLOG-INTERFACE-MODERNE-V2.md) | Seconde interface, à côté de Legacy | Codé le 2026-12-24. Fusionné (PR #42), essayé sur Windows à un écran. Reste l’essai à deux écrans ([`RECETTE.md`](RECETTE.md)). |
| [`BACKLOG-SUIVANT-PAR-ECRAN.md`](archive/BACKLOG-SUIVANT-PAR-ECRAN.md) | Suivant sur un seul écran | Codé dans Moderne. Tray, raccourcis et pipe local : non demandés. |
| [`specs/2026-10-02-interface-moderne-v2.md`](specs/2026-10-02-interface-moderne-v2.md) | P4 : dossier assigné à un écran | Pas commencé : modèle à trancher avant tout code. |

### Partiel / optionnel

| Fiche | Sujet | Reste |
|--------|--------|--------|
| [`BACKLOG-CODE-DORMANT.md`](archive/BACKLOG-CODE-DORMANT.md) | Code dormant, `dead_code`, i18n orphelines | `prolonger::poser`, `assets/stitch/*`, lot 4 jetons DS |
| [`BACKLOG-AMORCE-LANCEMENT-PREMIER-FOND.md`](archive/BACKLOG-AMORCE-LANCEMENT-PREMIER-FOND.md) | Premier fond lent + liste d’amorce | Lot 1 livré ; lot 2 logs délai **si** ressenti encore mauvais |

### Livré en recette — à traiter côté intégration si besoin

| Fiche | Sujet | Note |
|--------|--------|------|
| [`BACKLOG-PAUSE-PLEIN-ECRAN-RESSOURCES.md`](archive/BACKLOG-PAUSE-PLEIN-ECRAN-RESSOURCES.md) | Plein écran : geler chaque écran couvert | Recette OK 2026-09-24 (`feat/pause-plein-ecran-tous-ecrans`) |
| [`BACKLOG-VEILLE-ECRAN.md`](archive/BACKLOG-VEILLE-ECRAN.md) | Vitral est l’écran de veille Windows ; images d’amorce | Recette OK 2026-10-04 (`59cc342`). PR [#35](https://github.com/saulduarte-pdm/vitral/pull/35) fusionnée le 2026-10-04 (merge `177dc37`). |

---

## Clos — décision produit (souvent sans patch)

| Fiche | Sujet |
|--------|--------|
| [`BACKLOG-DISQUE-EXTERNE-ETEINT.md`](archive/BACKLOG-DISQUE-EXTERNE-ETEINT.md) | Disque externe éteint : silence accepté, sans patch (recette 2026-09-25) |
| [`BACKLOG-ROTATION-SANS-DOSSIERS.md`](archive/BACKLOG-ROTATION-SANS-DOSSIERS.md) | Rotation après suppression de tous les dossiers — pas un bug |
| [`BACKLOG-TRAY-ENTREES-WINDOWS.md`](archive/BACKLOG-TRAY-ENTREES-WINDOWS.md) | Entrées tray dupliquées — une icône, pas de patch tray |
| [`BACKLOG-HISTORIQUE-VUES-ENTRE-EN-COURS.md`](archive/BACKLOG-HISTORIQUE-VUES-ENTRE-EN-COURS.md) | Trop de « vue » entre en-cours — clos avec « plus récent en haut » |

---

## Livré / fait (archive)

| Fiche | Sujet |
|--------|--------|
| [`BACKLOG-STOP-VERROU-TRANSPORT.md`](archive/BACKLOG-STOP-VERROU-TRANSPORT.md) | STOP rouge verrouille l’UI (PR #22) |
| [`BACKLOG-PARAMETRES-COMPACT-VUE-ETENDUE.md`](archive/BACKLOG-PARAMETRES-COMPACT-VUE-ETENDUE.md) | Paramètres compacte → « Vue étendue » sans Retour géant (PR #23) |
| [`BACKLOG-PROFIL-HORS-FAVORIS.md`](archive/BACKLOG-PROFIL-HORS-FAVORIS.md) | Jouer hors favoris |
| [`BACKLOG-TRAY-SEEK-PLUS10-VIDEO-COURTE.md`](archive/BACKLOG-TRAY-SEEK-PLUS10-VIDEO-COURTE.md) | Tray : pas de +10 min si vidéo trop courte |
| [`BACKLOG-LIGNE-MESSAGE-SURSAUTS.md`](archive/BACKLOG-LIGNE-MESSAGE-SURSAUTS.md) | Sursauts compacte / ligne message |
| [`BACKLOG-JOURNAL-COMPTEUR-SESSION-EN-COURS.md`](archive/BACKLOG-JOURNAL-COMPTEUR-SESSION-EN-COURS.md) | Journal : compteur vs « session en cours » |
| [`BACKLOG-ETENDU-ETOILE-ECRAN-FAVORI.md`](archive/BACKLOG-ETENDU-ETOILE-ECRAN-FAVORI.md) | Tray : étoile devant Écran 1 / 2 (PR #14) |
| [`BACKLOG-RACCOURCIS-FAV-BAN.md`](archive/BACKLOG-RACCOURCIS-FAV-BAN.md) | Raccourcis globaux favori / bannir |
| [`BACKLOG-ROTATION-FLASH-APRES-BAN-FAV.md`](archive/BACKLOG-ROTATION-FLASH-APRES-BAN-FAV.md) | Flash après ban (remplacement) |
| [`BACKLOG-IMAGE-COURTE-APRES-VIDEO.md`](archive/BACKLOG-IMAGE-COURTE-APRES-VIDEO.md) | Image courte après fin de vidéo (recette 2026-09-26) |
| [`BACKLOG-ROTATION-PRECEDENT-SUIVANT.md`](archive/BACKLOG-ROTATION-PRECEDENT-SUIVANT.md) | Suivant revient à l’image quittée |
| [`BACKLOG-LISTES-PLUS-RECENT-EN-HAUT.md`](archive/BACKLOG-LISTES-PLUS-RECENT-EN-HAUT.md) | Listes : plus récent en haut (sauf dossiers) |
| [`BACKLOG-BANDE-STATUT-ALIGNEMENT.md`](archive/BACKLOG-BANDE-STATUT-ALIGNEMENT.md) | Bande statut étendue : alignement vertical |
| [`BACKLOG-BANDE-STATUT-SEPARATEURS.md`](archive/BACKLOG-BANDE-STATUT-SEPARATEURS.md) | Bande statut compacte : séparateurs ` · ` à l’arrêt |
| [`BACKLOG-PROFIL-FAVORIS-COMPACT.md`](archive/BACKLOG-PROFIL-FAVORIS-COMPACT.md) | Compacte : libellé « Favoris » quand favoris actif |
| [`BACKLOG-COMPTEUR-VUES-FAVORIS-COMPACT.md`](archive/BACKLOG-COMPTEUR-VUES-FAVORIS-COMPACT.md) | Compacte : compteur vues en profil Favoris |
| [`BACKLOG-PUITS-LABEL-M-COMPACT.md`](archive/BACKLOG-PUITS-LABEL-M-COMPACT.md) | Compacte : M1 / M2 même typo que l’étendu |
| [`BACKLOG-APP-METHODES-DOMAINES.md`](archive/BACKLOG-APP-METHODES-DOMAINES.md) | Méthodes `App` extraites par domaine |

---

## Entretien de cet index

Quand une fiche `BACKLOG-*.md` change de statut, mettre à jour **la fiche** puis **ce fichier** (section et date en tête).
