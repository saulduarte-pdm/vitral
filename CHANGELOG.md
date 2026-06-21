# Changelog

Toutes les modifications notables de ce projet sont documentées dans ce fichier.

Le format suit [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/),
et le projet adhère au [versionnage sémantique](https://semver.org/lang/fr/).

## [Non publié]

### Ajouté

- Option « Lancer au démarrage de Windows » (case à cocher), gérée via la clé de
  registre utilisateur `HKCU\...\Run` : activation et désactivation, sans
  privilège administrateur ni tâche planifiée.

### Modifié

- Mode d'affichage des fonds passé de `DWPOS_FILL` (remplissage avec recadrage) à
  `DWPOS_FIT` (image entière mise à l'échelle de l'écran, centrée, ratio
  préservé).

### À venir (idées)

- Workflow de release GitHub Actions (`.github/workflows/release.yml`) publiant
  le binaire Windows sur un tag `v*`. Présent dans le dépôt, à activer/ajuster
  selon le dépôt cible.

## [0.1.0] - 2026-06-21

Première version.

### Ajouté

- Rotation de fonds d'écran multiécran via `IDesktopWallpaper` (COM), une image
  par moniteur.
- Interface graphique minimale `eframe`/`egui` (feature `glow`, sans web) :
  ajout/suppression de dossiers, liste des dossiers, Démarrer/Arrêter,
  Rafraîchir, réglage de l'intervalle.
- Sélecteur de dossier natif Win32 via `rfd`.
- Scan de dossiers non récursif et ponctuel (démarrage et Rafraîchir
  uniquement), filtrage par extension insensible à la casse.
- Playlist à mélange Fisher-Yates avec curseur : aucune répétition avant
  épuisement, remélange en bout de liste.
- Attente dormante reposant sur `request_repaint_after` (aucun thread de
  polling, aucune activité disque entre deux ticks).
- Persistance `config.json` (dossiers + intervalle), écrite uniquement sur
  action utilisateur ; intervalle ramené au minimum (`MIN_INTERVAL_SECS = 5 s`)
  au chargement.
- Tests unitaires : playlist, scan/filtre d'extensions, round-trip et clamp de
  la configuration.

[Non publié]: https://github.com/<À COMPLÉTER : owner>/<À COMPLÉTER : repo>/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/<À COMPLÉTER : owner>/<À COMPLÉTER : repo>/releases/tag/v0.1.0
