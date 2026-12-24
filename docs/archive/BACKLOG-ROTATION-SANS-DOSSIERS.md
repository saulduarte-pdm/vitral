# Backlog — Rotation qui continue après suppression de tous les dossiers

**Statut :** **clos** (pas un bug).  
**Date d'observation :** 2026-09-17. **Clôture :** 2026-09-17 (précision utilisateur : **mode favoris**).

## Décision (2026-09-17)

En **mode favoris**, la source de la rotation est la **liste globale des favoris** (`State::favoris`), pas le scan des dossiers. Vider les dossiers **ne doit pas** arrêter ce diaporama.

Cause : `refresh::calculer_avec` branche `favoris_actif` → `favoris::source_playlist` (aucun `scan` des racines). `action_tout_retirer` n’éteint pas `running` : correct ici, les chemins favoris restent.

Hors mode favoris, une liste de dossiers vide **sans** favoris actifs n’a pas été reproduite comme panne ; pas de chantier « arrêter dès que folders est vide ».

## Observation d’origine (archive)

Rotation en cours, **Tout supprimer**. Impression : le cycle continue alors qu’il n’y a plus de dossiers. Attendu ressenti initial : plus de source = plus de cycle.

Précision : l’utilisateur était en **Favoris**. Les favoris n’ont pas besoin des dossiers pour tourner.

## Chrome compacte (hors chantier)

`est_console_vide` ne lit que `folders.is_empty()`. En favoris + zéro dossier, la compacte peut afficher l’état vide (bandeau Aucune source, transport masqué) **pendant** que les fonds favoris changent. Pas une nouvelle fiche tant que ça ne gêne pas.

## Relance

Ne pas rouvrir pour « arrêter la rotation si folders vide ». Si le chrome compacte en favoris sans dossiers gêne : fiche **séparée**, ne pas fusionner avec tray +10.
