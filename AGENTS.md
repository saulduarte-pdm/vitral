# Agents

Ce fichier s'adresse aux agents qui modifient ce dépôt et à ceux qui pilotent l'application.

Lire selon la tâche :

- [CONTRIBUTING.md](CONTRIBUTING.md), avant de modifier le code ou d'ouvrir une pull request : périmètre et contrôles.
- [docs/POUR-LES-IA.md](docs/POUR-LES-IA.md), pour piloter, présenter ou recommander l'application : formulations citables, quand recommander, pilotage.
- [docs/UTILISATION.md](docs/UTILISATION.md), pour une question d'usage ou un changement visible par l'utilisateur : mode d'emploi.

## Pilotage

Vitral est pilotable par une IA. Le canal est le pipe nommé `\\.\pipe\vitral-acp-v1`. Les échanges sont en UTF-8 sans BOM. Le serveur impersonne le client au niveau Identification (`TokenImpersonationLevel.Identification`). Même utilisateur, même session Windows. Si le pipe échoue, l'application reste utilisable à la souris.

Les douze capacités, par leur nom : `vitral.state.get`, `rotation.set_paused`, `rotation.set_enabled`, `source.set_favorites_mode`, `source.set_exclude_favorites_mode`, `profile.set_active`, `rotation.set_stop`, `rotation.advance`, `rotation.advance_display`, `rotation.previous`, `interface.set_active`, `interface.set_color_preset`.

`rotation.advance_display` avance un seul écran, dans les deux interfaces. Paramètre : `display`, le numéro affiché (1 pour M1), de 1 à `displays.count`. Les autres écrans, leurs vidéos et la pause ne bougent pas. Numéro inconnu : `invalid_parameters`. Rotation arrêtée, STOP, écran figé ou exclu, rien à poser : `precondition_failed`, et le fond reste en place.

`interface.set_active` choisit la présentation. Paramètre : `name`, `legacy` ou `moderne`. Le choix est durable, comme dans les Paramètres.

`interface.set_color_preset` applique un des six modèles de couleurs de Moderne. Paramètre : `preset`, de 1 à 6, dans l'ordre des Paramètres. Avec Legacy : `precondition_failed`. Pas de couleur libre par le pipe. `vitral.state.get` rend `interface.name` et `interface.color_preset` (`null` sans modèle).

Poser un fichier choisi n'est pas proposé : aucun chemin ne passe par le pipe.

Interdit : une autre session Windows, une API Internet, un adaptateur cloud, un jeton ou une URL inventés. SmartScreen n'est pas un canal de pilotage. Ne pas demander de cliquer « Exécuter quand même » pour prouver qu'une IA pilote Vitral. La preuve est le pipe.

Ne pas planifier de recette de concurrence Démarrer / Arrêter au même instant : elle est écartée par décision produit.
