# Audit consolidé détaillé — `Sauldu/vitral`

> **ARCHIVÉ le 2026-07-23 — document soldé, ne plus utiliser comme backlog.**
>
> Ce document a servi de backlog actif entre le 2026-07-02 et le 2026-07-23. Toutes les
> priorités listées dans « Priorités d'évolution recommandées » ont été livrées ; le corps
> du texte ci-dessous n'a jamais été mis à jour au fil des livraisons et décrit donc encore
> les items comme ouverts. Il est conservé pour l'historique d'analyse, pas pour l'état.
>
> | Item | Livré | Commit / spec |
> |---|---|---|
> | P1-1 onboarding public | oui | — |
> | P1-2 doc `WorkerW` | oui | — |
> | P1-3 ancrage tray multi-écran | oui | `docs/archive/specs/2026-07-20-p1-3-ancrage-tray-multi-ecran.md` |
> | P1-4 confiance `mpv.exe` | oui | `2f8f42a`, `6025ff5` — `docs/archive/specs/2026-07-20-p4-confiance-mpv.md` |
> | P2-1 découpage `main.rs` | oui | — |
> | P2-2 round-trip config / state | oui | — |
> | P2-3 audit CI dépendances Windows | oui | `7df91ac` |
> | P2-4 benchmark idle | clos sans refactor | `939f6fb` — `docs/archive/specs/2026-07-22-p2-4-benchmark-idle.md` |
> | P3-1 raccourcis MAO | oui | — |
> | P3-2 normalisation chemins multilingues | oui | `9f2b5e0` |
> | P3-3 durées vidéo non résolues par le Shell | oui | `8181950` — `docs/archive/specs/2026-07-23-p3-3-durees-video-shell.md` |
>
> Hors backlog d'audit : Alt+Tab sur fenêtre masquée livré le 2026-07-22 (`ff54b1d`).

## Objet du document

Ce document consolide plusieurs audits statiques indépendants du dépôt `Sauldu/vitral` afin de fournir une base de décision exploitable par un relecteur automatisé ou un agent de revue de code. Le but est de trancher entre les divergences, de conserver les points les plus robustes, et de préparer un plan d’évolution priorisé sans proposer de patch directement applicable.

## Périmètre et méthode

- Analyse en lecture seule.
- Aucune modification de fichier, aucune commande d’écriture, aucun démarrage de processus applicatif.
- Les conclusions ci-dessous combinent plusieurs rapports fournis séparément, avec arbitrage des contradictions.
- Les affirmations ne sont retenues comme fortes que lorsqu’elles reviennent dans plusieurs audits ou lorsqu’elles sont cohérentes avec la structure technique décrite.

## Résumé exécutif

`vitral` est un projet Windows Rust très abouti, particulièrement pertinent pour un usage multi-écran et MAO / faible latence. Le cœur fonctionnel est cohérent : rotation native via `IDesktopWallpaper`, vidéo via `mpv.exe`, tray discret, raccourcis globaux, mono-instance, et stratégie idle extrêmement sobre. Les points de fragilité portent surtout sur la couche Windows non documentée autour de `WorkerW`, l’ancrage tray multi-écran, la concentration excessive de logique dans `main.rs`, et l’onboarding public qui reste trop flou pour une diffusion large.

## Synthèse arbitrée des audits

### Forces qui convergent

1. La stratégie de performance est remarquable : aucun décodage d’image dans le processus principal, aucune activité disque entre les rotations, et un mécanisme de réveil basé sur `request_repaint_after` plutôt qu’une boucle CPU active.
2. La séparation entre logique pure et intégration Win32 est réelle sur plusieurs modules critiques comme `video.rs`, `workerw.rs` et `wallpaper.rs`.
3. Les tests unitaires ciblent plusieurs fonctions pures et cas limites, ce qui est très positif pour la stabilité.
4. La release CI épingle `mpv` par version et SHA256, ce qui constitue une bonne pratique forte de supply-chain.
5. L’identité du projet est nette : outil discret, portable, sans télémétrie, orienté Windows natif et faible empreinte.

### Faiblesses qui convergent

1. `main.rs` et `ui.rs` sont trop volumineux, ce qui concentre trop d’états et rend les évolutions plus risquées.
2. La partie vidéo repose sur un contournement Win32 fragile, même si le code le reconnaît et le compense partiellement.
3. L’ancrage tray calculé à partir de `SPI_GETWORKAREA` semble inadapté à certaines topologies multi-écrans.
4. La documentation publique est soit insuffisante, soit au minimum pas démontrée comme suffisante pour un utilisateur non technique.
5. La vérification d’intégrité de `mpv.exe` à l’exécution n’apparaît pas comme garantie dans les rapports fournis.

## Architecture et découpage

Le dépôt ressemble à un exécutable Windows unique écrit en Rust, organisé autour de modules clairs : configuration, wallpaper, WorkerW, vidéo, rotation, scanner, hotkeys, tray, état, i18n, diagnostic, mono-instance, chemins et démarrage automatique. Cette structure est saine, mais l’orchestration centrale reste trop dense. La dette technique n’est pas un défaut de concept, mais un excès de centralisation dans `main.rs` et, dans une moindre mesure, `ui.rs`.

### Points observés

- `struct App` agrège de nombreux états hétérogènes.
- Les fonctions d’UI et de coordination runtime sont fortement imbriquées.
- Certaines responsabilités pourraient être extraites sans modifier le comportement.

### Conséquence

Le code reste utilisable, mais chaque nouveau comportement aura un coût cognitif élevé. Le risque principal n’est pas un bug immédiat ; c’est une vitesse de développement qui va se dégrader à mesure que le projet mûrit.

## Win32, COM et `unsafe`

L’usage de Win32 et COM semble volontairement direct et bien assumé. Les blocs `unsafe` sont localisés autour des bindings Windows, ce qui est acceptable pour ce type de projet. Le point délicat est le hack `WorkerW`, basé sur un message privé non documenté. Cette technique fonctionne dans de nombreux cas connus, mais elle reste intrinsèquement fragile face aux changements d’Explorer ou aux builds Windows futurs.

### Ce qui est rassurant

- Le code reconnaît la fragilité du mécanisme.
- Un fallback spécifique pour Windows 11 24H2+ est mentionné.
- Des watchdogs et hooks WinEvent limitent les pannes silencieuses.

### Ce qui reste risqué

- La vidéo en fond dépend d’un comportement non documenté.
- Une mise à jour Windows peut dégrader la fonctionnalité sans casser le reste de l’application.
- La robustesse réelle doit être confirmée sur plusieurs versions Windows récentes.

## Sécurité Windows et supply-chain

Le projet montre de bonnes pratiques sur plusieurs axes : usage de `HKCU` plutôt que `HKLM` pour le démarrage automatique, release avec checksum SHA256 pour `mpv`, écriture atomique de configuration, et absence de dépendance réseau. Les risques principaux sont plus subtils : substitution locale de `mpv.exe`, dépendances natives à surveiller, et incertitudes liées à la chaîne de build Windows uniquement si la vérification n’est pas complète côté runtime.

### Arbitrage

- Le risque de supply-chain n’est pas élevé au sens classique d’un logiciel réseau.
- Le point le plus important reste la confiance dans le binaire externe `mpv.exe`.
- La vérification en release est bonne, mais une vérification runtime renforcerait la posture de sécurité.

## Performance et contrainte MAO

C’est probablement le point le plus fort du projet. Les audits convergent pour dire que l’application respecte très bien la contrainte de sobriété : aucune boucle active entre les rotations, aucune activité disque inutile, et un design adapté aux usages sensibles à la latence. Pour une cible MAO, cette orientation n’est pas juste “sympa” ; elle fait partie de la proposition de valeur.

### Points remarquables

- Délégation du rendu image au shell Windows.
- Vidéo externalisée dans `mpv`.
- Profil release compact et optimisé.
- Philosophie de silence entre les événements.

### Nuance

Le modèle de fenêtre “hors écran” pour simuler une minimisation peut laisser subsister une faible activité d’UI, même si elle semble acceptable. Cet aspect mérite un benchmark réel, mais ne remet pas en cause l’orientation générale.

## UX et compatibilité Windows

L’interface est décrite comme discrète, native, et adaptée à une utilisation tray. Les points d’attention portent surtout sur les configurations multi-écrans non triviales et sur le comportement de la fenêtre cachée. Le projet semble bien pensé pour les cas courants, mais certaines topologies de bureau Windows peuvent produire des décalages ou des effets visuels peu élégants.

### Problèmes prioritaires

- Calcul de zone de travail via `SPI_GETWORKAREA`.
- Fenêtre cachée déplacée hors écran, potentiellement visible dans Alt+Tab.
- Dépendance aux comportements de l’Explorateur Windows pour la vidéo de fond.

## Testabilité et qualité du code

La testabilité est meilleure que dans beaucoup de projets Win32 comparables. Les modules à logique pure sont bien candidats à des tests, et certains semblent déjà couverts. En revanche, les modules d’UI et d’intégration Shell sont moins bien protégés par des tests unitaires, ce qui est normal mais laisse une partie de la surface fonctionnelle reposant sur les tests manuels.

### Lecture consolidée

- Bon niveau de tests sur la logique métier pure.
- Faible couverture sur les modules `ui.rs`, `tray.rs`, `shellops.rs` ou équivalents selon les audits.
- Besoin d’améliorer les tests de round-trip sur config et état si ce n’est pas déjà uniforme.

## Documentation et diffusion

C’est probablement le point le plus contradictoire entre les audits. Un rapport dit que la documentation est exceptionnelle ; un autre affirme qu’elle est insuffisante ou absente. La synthèse prudente est la suivante : le code peut être très bien commenté, mais cela ne suffit pas à garantir une adoption publique fluide. Pour un utilisateur final, les sujets essentiels restent le placement de `mpv.exe`, les limites de Windows, les versions testées, et le comportement attendu si la vidéo ne fonctionne pas.

### Conclusion d’arbitrage

- La documentation technique interne semble forte.
- La documentation d’onboarding public doit être considérée comme à vérifier ou à compléter.
- Pour un passage à l’échelle, un guide d’installation et de dépannage explicite est essentiel.

## Évaluation consolidée par critère

| Critère | Note /10 | Lecture consolidée |
|---|---:|---|
| Fonctionnalités | 8.8 | Couverture riche, cohérente, utile, avec un vrai différenciateur vidéo + multi-écran. |
| Architecture | 6.8 | Bonne modularité globale, mais `main.rs` et `App` restent trop centralisés. |
| Qualité Rust | 8.1 | Idiomes corrects, `unsafe` contenu, erreurs bien gérées, structure propre. |
| Sécurité Windows | 7.4 | Bonnes pratiques visibles, mais `WorkerW` et `mpv.exe` restent des points sensibles. |
| Performance | 9.2 | Très forte orientation MAO, sobriété réelle et bien pensée. |
| Compatibilité Windows | 7.4 | Bonne base, mais multi-écran et builds Windows futurs doivent être mieux encadrés. |
| Stabilité | 7.8 | Watchdogs et garde-fous réels, mais dépendance à l’Explorer Windows pour la vidéo. |
| UX et accessibilité | 7.2 | Discret et efficace, mais quelques cas multi-écrans et mode caché restent imparfaits. |
| Testabilité | 7.6 | Bon socle sur les fonctions pures, couverture incomplète de l’UI et de Shell. |
| Documentation | 6.9 | Contenu probablement riche côté code, mais onboarding public à confirmer et renforcer. |
| CI/CD et release | 8.0 | Pipeline sérieux, checksum sur mpv, mais marge sur la vérification runtime et l’audit ciblé. |
| Maintenabilité | 6.7 | Bonne base modulaire, mais dette de concentration centrale encore trop élevée. |

### Note globale consolidée

**7.8 / 10**

Cette note reflète un projet techniquement très solide, mais encore freiné par quelques dettes structurelles et d’adoption. Le cœur de valeur est réel ; la maturité de diffusion large reste le principal axe d’amélioration.

## Intérêt public consolidé

| Dimension publique | Note /10 | Lecture consolidée |
|---|---:|---|
| Utilité quotidienne | 8.7 | Résout un vrai besoin sur Windows multi-écran. |
| Différenciation | 8.4 | Peu d’alternatives combinent légèreté, MAO et vidéo fond de bureau. |
| Public MAO et faible latence | 9.3 | Point fort majeur du projet. |
| Simplicité d’adoption | 6.6 | Installation portable simple sur le papier, mais le contexte Windows et mpv demandent de la clarté. |
| Vie privée et confiance | 9.4 | Pas de télémétrie, pas de cloud, modèle local transparent. |
| Maturité pour diffusion | 6.9 | Solide pour des utilisateurs techniques, encore perfectible pour le grand public. |
| **INTÉRÊT PUBLIC GLOBAL** | **8.2 / 10** | Outil niche de haute valeur, surtout pour les utilisateurs Windows avancés et MAO. |

## Priorités d’évolution recommandées

### P0 / P1

1. Clarifier l’onboarding public : installation, `mpv.exe`, limites Windows, versions testées.
2. Sécuriser ou au minimum décrire clairement le support vidéo `WorkerW`.
3. Corriger l’ancrage tray multi-écran sur les configurations avec barre des tâches secondaire.
4. Réduire le risque de substitution locale de `mpv.exe` par une vérification runtime ou une alerte explicite.

### P2

1. Découper `main.rs` et les sous-états de `App`.
2. Ajouter ou renforcer les tests de round-trip config / state.
3. Auditer plus précisément la chaîne CI/CD pour les dépendances Windows et le verrouillage des versions.
4. Benchmarker le coût idle réel du mode “fenêtre cachée” si ce point est important sur cible MAO.

### P3

1. Harmoniser et documenter les raccourcis globaux avec les logiciels MAO.
2. Améliorer les cas de chemin et de normalisation si des bibliothèques multilingues sont gérées.
3. Documenter la limitation éventuelle des durées vidéo non résolues par le Shell.

## Verdict final consolidé

- **Niveau de maturité** : bêta avancée.
- **Public recommandé** : utilisateurs Windows multi-écrans, musiciens MAO, utilisateurs avancés, développeurs Rust intéressés par Win32.
- **Public non recommandé** : grand public non technique, environnements d’entreprise très verrouillés, utilisateurs Insider, personnes exigeant une robustesse vidéo universelle.
- **5 forces principales** : performance MAO, sobriété idle, architecture native Windows, watchdogs et garde-fous, valeur d’usage réelle.
- **5 recommandations les plus rentables** : clarifier la doc, réduire la centralisation de `main.rs`, corriger l’ancrage tray, durcir la confiance autour de `mpv.exe`, mieux cadrer `WorkerW`.
- **Éléments impératifs avant diffusion élargie** : onboarding public, gestion explicite de la vidéo, compatibilité multi-écran, documentation des limites Windows, réduction des ambiguïtés sur `mpv.exe`.
- **Éléments à ne pas modifier** : absence de décodage image dans le process, absence de polling permanent, binaire portable, approche native Windows, philosophie MAO faible empreinte.

## Orientation pour les évolutions futures

Le projet ne doit pas chercher à devenir plus “générique” ou plus lourd. La bonne trajectoire consiste à conserver la vision originale, tout en supprimant les points qui freinent la diffusion et la maintenance : centralisation excessive, limites de compatibilité Windows, ambiguïtés de sécurité locale, et documentation d’adoption trop faible.

En pratique, la meilleure stratégie est :
1. **stabiliser** la promesse MAO,
2. **sécuriser** la chaîne de confiance,
3. **découper** le noyau central,
4. **documenter** les limites réelles,
5. **préserver** la légèreté et la discrétion du produit.
