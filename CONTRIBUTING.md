# Contribuer

Merci de l'intérêt porté au projet. Ce dépôt est volontairement minimaliste ;
les contributions sont les bienvenues dans ce cadre.

## Périmètre

Le projet vise un rotateur de fonds d'écran discret pour une machine de MAO
(production audio temps réel). La contrainte centrale est la sobriété :

- aucune image chargée/décodée en RAM (décodage délégué au shell Windows) ;
- aucune activité disque entre deux ticks ;
- pas de watcher de système de fichiers, pas de cache, pas de miniatures,
  pas de base de données, pas de log permanent.

Les propositions qui augmentent l'empreinte RAM ou l'activité disque, ou qui
ajoutent un thread de polling, seront refusées. En cas de doute entre deux
approches, privilégier la plus simple.

## Style de code

- Code (identifiants, types) en anglais ; commentaires et docstrings en
  français.
- Annotations de types explicites quand elles clarifient l'intention.
- Pas d'emoji dans le code ni dans la documentation.
- Ne pas ajouter de dépendance, fonctionnalité ou abstraction non nécessaire.

## Vérifications avant toute Pull Request

Toutes ces commandes doivent passer (PowerShell, depuis la racine du dépôt) :

```powershell
pwsh -File tools/count_lignes_production.ps1
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

Le premier contrôle échoue si un fichier de `src/` dépasse 800 lignes de
production (hors `#[cfg(test)]`) ; il est rejoué en CI.

Cible de compilation : `stable-x86_64-pc-windows-msvc`.

## Tests

Ajouter des tests unitaires pour toute logique nouvelle (scan, playlist,
configuration). Les modules COM/GUI ne sont pas testables automatiquement :
décrire la vérification manuelle dans la description de la PR. La liste de
contrôle historique est dans [docs/RECETTE.md](docs/RECETTE.md).
