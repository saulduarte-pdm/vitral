# Politique de confidentialité — Vitral

Dernière mise à jour : 26 décembre 2026.

Vitral est un programme Windows qui change le fond d’écran à partir de dossiers que vous choisissez sur votre ordinateur. Cette politique décrit ce qui reste sur la machine.

## Données

Vitral ne crée pas de compte, ne demande pas d’identifiant, et n’envoie rien à un serveur. Il n’y a pas de télémétrie, pas de publicité, pas d’analyse d’usage.

Sur l’ordinateur, Vitral lit :

- les dossiers d’images et de vidéos que vous indiquez ;
- la configuration et l’historique de rotation, dans `%APPDATA%\Vitral\` (`config.json`, `state.json`) ;
- quelques réglages Windows que vous activez vous-même : lancement au démarrage, écran de veille, fond d’écran.

Vitral écrit uniquement ces réglages et deux journaux locaux : `diagnostic.log`, et `acp-audit.jsonl` pour les commandes reçues d’un autre programme de votre session. Rien de tout cela n’est transmis.

## Programmes sur la même session

Vitral ouvre un canal local (`\\.\pipe\vitral-acp-v1`) pour qu’un programme déjà lancé dans votre session Windows puisse lui envoyer des commandes. Ce canal ne sort pas de la machine.

La lecture vidéo lance `mpv.exe`, fourni avec Vitral, sur un fichier local, sans configuration mpv personnelle. Vitral ne lui demande pas d’ouvrir une adresse réseau.

## Partage

Aucune donnée personnelle n’est vendue, louée ou transmise à un tiers par Vitral.

## Contact

Questions : ouvrir un ticket sur https://github.com/saulduarte-pdm/vitral/issues
