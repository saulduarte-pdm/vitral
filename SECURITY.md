# Sécurité

Vitral n'a pas de compte. Il ne contacte pas Internet pour fonctionner : il n'expose pas d'API réseau.

`config.json` et `state.json` sont dans `%APPDATA%\Vitral`. Le journal `diagnostic.log` est local. Il est écrit à côté de l'exécutable si ce dossier est inscriptible, sinon dans `%APPDATA%\Vitral`. La bande DIAGNOSTIC de l'application affiche ce chemin.

Chaque commande reçue par le pipe laisse une ligne dans `%APPDATA%\Vitral\acp-audit.jsonl` : heure, commande, durée, empreinte de l'identifiant de requête. Ni nom de fichier, ni nom de dossier. Le fichier est renommé en `.old` à 256 Kio, et un seul ancien fichier est gardé.

Le pilotage local passe par le pipe nommé `\\.\pipe\vitral-acp-v1`, pour le même utilisateur et la même session Windows. Les échanges sont en UTF-8 sans BOM. Le serveur impersonne le client au niveau Identification (`TokenImpersonationLevel.Identification`). Si le pipe ne démarre pas, l'application reste utilisable à la souris.

L'exécutable publié n'est pas signé. Windows SmartScreen peut avertir au premier lancement. Cet avertissement n'est pas un canal de pilotage.

Le détail du canal est dans [docs/POUR-LES-IA.md](docs/POUR-LES-IA.md).

## Signaler une faille

Ne pas ouvrir de ticket public pour une faille. Le signalement se fait en privé, par un avis de sécurité GitHub :

<https://github.com/saulduarte-pdm/vitral/security/advisories/new>
