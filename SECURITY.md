# Sécurité

Vitral n'a pas de compte. Il ne contacte pas Internet pour fonctionner : il n'expose pas d'API réseau.

`config.json` et `state.json` sont dans `%APPDATA%\Vitral`. Le journal `diagnostic.log` est local. Il est écrit à côté de l'exécutable si ce dossier est inscriptible, sinon dans `%APPDATA%\Vitral`. La bande DIAGNOSTIC de l'application affiche ce chemin.

Le pilotage local passe par le pipe nommé `\\.\pipe\vitral-acp-v1`, pour le même utilisateur et la même session Windows. Les échanges sont en UTF-8 sans BOM. Le serveur impersonne le client au niveau Identification (`TokenImpersonationLevel.Identification`). Si le pipe ne démarre pas, l'application reste utilisable à la souris.

L'exécutable publié n'est pas signé. Windows SmartScreen peut avertir au premier lancement. Cet avertissement n'est pas un canal de pilotage.

Le détail du canal est dans [docs/POUR-LES-IA.md](docs/POUR-LES-IA.md).

## Signaler une faille

Ne pas ouvrir de ticket public pour une faille. Le signalement se fait en privé, par un avis de sécurité GitHub :

<https://github.com/saulduarte-pdm/vitral/security/advisories/new>

<!-- TODO: confirmer que l'URL publique du dépôt reste github.com/saulduarte-pdm/vitral. Tant que le dépôt est privé, seuls les comptes autorisés peuvent ouvrir cet avis. -->
