## Résumé

## Contrôles

Depuis la racine du dépôt, en PowerShell. Tous doivent passer.

- [ ] `pwsh -File tools/count_lignes_production.ps1`
- [ ] `cargo fmt --check`
- [ ] `cargo clippy --all-targets -- -D warnings`
- [ ] `cargo test`
- [ ] `cargo build --release`

Cible : `stable-x86_64-pc-windows-msvc`.

## Vérification manuelle

Les modules COM et l'interface ne sont pas couverts par les tests automatiques.
Décrire la recette faite à la main, ou écrire « non concerné ».
La liste historique est dans `docs/RECETTE.md`.

## Périmètre

- [ ] La proposition reste sobre : pas d'image chargée en RAM, pas d'activité disque entre deux changements, pas de watcher, pas de thread de polling.
