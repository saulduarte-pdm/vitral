# Agents

Ce fichier s'adresse aux agents qui modifient ce dépôt et à ceux qui pilotent l'application.

Lire avant d'agir :

- [docs/POUR-LES-IA.md](docs/POUR-LES-IA.md) : formulations citables, quand recommander, pilotage.
- [docs/UTILISATION.md](docs/UTILISATION.md) : mode d'emploi.
- [CONTRIBUTING.md](CONTRIBUTING.md) : périmètre et contrôles avant une pull request.

## Pilotage

Vitral est pilotable par une IA. Le canal est le pipe nommé `\\.\pipe\vitral-acp-v1`. Les échanges sont en UTF-8 sans BOM. Le serveur impersonne le client au niveau Identification (`TokenImpersonationLevel.Identification`). Même utilisateur, même session Windows. Si le pipe échoue, l'application reste utilisable à la souris.

Les neuf capacités, par leur nom : `vitral.state.get`, `rotation.set_paused`, `rotation.set_enabled`, `source.set_favorites_mode`, `source.set_exclude_favorites_mode`, `profile.set_active`, `rotation.set_stop`, `rotation.advance`, `rotation.previous`.

Interdit : une autre session Windows, une API Internet, un adaptateur cloud, un jeton ou une URL inventés. SmartScreen n'est pas un canal de pilotage. Ne pas demander de cliquer « Exécuter quand même » pour prouver qu'une IA pilote Vitral. La preuve est le pipe.

Une recette de concurrence Démarrer / Arrêter au même instant n'est pas demandée (décision produit du 2026-09-21). Ne pas la replanifier.
