# Plan : Veille d'écran

> Source : `docs/archive/BACKLOG-VEILLE-ECRAN.md` (cadrage 2026-10-02).
> Ce n'est pas une extension de `docs/PLAN.md` (remise en ordre, autre chantier).
>
> **2026-10-04.** Recette Windows notée OK (plein écran, aperçu, gel, STOP).
> Les cases manuelles sont cochées. Restent ouvertes : absence de décodage
> image, tests unitaires du plan de couverture, et plafond 800 / fmt / clippy /
> tests / build release — ce ne sont pas des gestes de la recette.

Deux tranches. Une tranche = une PR. Chaque tranche laisse l'application
fonctionnelle, les vérifications de `CONTRIBUTING.md` vertes, et peut être la
dernière du chantier.

Histoires couvertes :

1. Cocher la case dans les paramètres Vitral, puis voir l'amorce en veille, Vitral fermé.
2. Un écran sans image reste noir et couvert. Aucune image : la veille ne s'installe pas.
3. Session en cours : la vidéo se fige, la minuterie aussi, reprise au mouvement, amorce non consommée.
4. STOP en cours : la veille ne s'installe pas, l'écran reste noir.
5. Vitral ne s'inscrit pas tout seul et n'ouvre pas de réglage.

## Décisions architecturales

- **Lancement** : le même programme, que Windows démarre en mode veille (`/s` plein écran, `/p` aperçu, `/c` configurer). Le build fournit un `.scr`. `/c` n'ouvre toujours aucune fenêtre.
- **Case** : dans les paramètres Vitral, bande système, à côté de « Lancer au démarrage ». Décochée par défaut. Cochée, Vitral se désigne comme écran de veille Windows. Décochée, il se retire seulement s'il est l'écran de veille actuel. À l'ouverture des paramètres, la case se relit depuis Windows. Ce n'est pas une inscription silencieuse à l'installation.
- **Lecture seule** : la veille lit l'amorce déjà persistée. Elle ne l'écrit pas, ne la consomme pas, ne change pas le fond posé. Le format de `state.json` reste celui d'aujourd'hui.
- **Lot** : le partage images / écrans est celui du lot utilisable déjà en place (images seulement, chemins manquants sautés, le lot peut être plus court que la liste d'écrans). Pas une deuxième règle d'appariement.
- **Affichage** : un cache par écran, image ou noir. Pas une pose de fond. Aucune image décodée dans le processus : Windows peint le fichier, comme pour la pose actuelle. Pas de miniature, pas de cache disque.
- **Configurer** : `/c` ne ouvre aucune fenêtre Vitral.
- **Session vivante** : un signal au début, un signal à la fin. Pas le réveil de fenêtre qu'une seconde instance fait aujourd'hui. Pas de thread qui interroge l'inactivité : Windows décide quand la veille commence et quand elle s'arrête.
- **STOP** : seule l'instance déjà ouverte sait si le STOP est en cours. Elle répond avant tout cache. Si le STOP est actif, la veille sort sans rien montrer.
- **Sobriété** : pas de dépendance nouvelle, pas d'activité disque une fois le cache affiché, pas de sonde en tâche de fond.
- **Normes** : identifiants en anglais, commentaires en français, pas d'emoji. Logique nouvelle couverte par des tests unitaires. Fenêtres et COM : vérification manuelle décrite dans la PR.
- **Plafond 800** : `tools/count_lignes_production.ps1` doit passer. Le compte est le code de production de chaque fichier de `src/`, hors `#[cfg(test)]`. Tout fichier nouveau naît sous 800. Le mode veille vit dans des modules nouveaux. On n'ajoute pas ce comportement dans un fichier déjà proche du plafond : si l'accroche le ferait dépasser, on extrait d'abord, dans la même tranche. Aucune exception.

Chaque tranche, avant d'être considérée faite, passe aussi : `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `cargo build --release`.

---

## Phase 1 : Veille, Vitral fermé

**User stories** : 1, 2, 5

### Ce qu'on livre

Vitral est fermé. L'utilisateur a coché la case dans les paramètres. La veille affiche l'amorce : une image par écran servi, noir couvert sur les écrans sans image, jusqu'au mouvement. S'il n'y a aucune image utilisable, ou si la case est décochée, le programme sort tout de suite et le bureau ne change pas. L'aperçu Windows montre la même amorce quand la case est cochée. Configurer ne fait rien. L'état persisté et le fond déjà posé sont intacts.

### Critères d'acceptation

- [x] Une case dans les paramètres système, décochée par défaut. Cochée, Vitral devient l'écran de veille Windows. Décochée, il ne l'est plus.
- [ ] Si Windows refuse l'écriture, la case revient à l'état réel. Pas couvert par la recette du 2026-10-04.
- [x] Case cochée, Vitral fermé, lancement veille : chaque écran du lot montre son image, les autres sont noirs et couverts, jusqu'à la souris ou le clavier.
- [x] Case décochée : la veille sort tout de suite, même si Windows lance encore le programme.
- [x] Aucune image utilisable : sortie immédiate, bureau inchangé, aucune fenêtre laissée.
- [x] L'aperçu du panneau Windows montre l'amorce, sans lancer la veille plein écran.
- [x] Configurer ne ouvre pas de fenêtre.
- [x] `state.json` inchangé après un passage en veille. Le fond posé est le même qu'avant.
- [ ] Le processus ne décode pas les fichiers image.
- [ ] Tests unitaires du plan de couverture (lot plein, lot partiel, lot vide).
- [ ] Plafond 800 tenu, fmt, clippy, tests et build release verts.

## Bloquée par

Aucune — démarrable immédiatement.

---

## Phase 2 : Veille pendant une session

**User stories** : 3, 4

### Ce qu'on livre

Vitral tourne. Windows lance la veille. Avant d'afficher, la veille demande à l'instance en cours. Si le STOP est actif, elle sort sans cache : l'écran reste noir. Sinon l'instance fige la vidéo et la minuterie, puis la veille montre l'amorce comme en phase 1. Au mouvement, la veille disparaît, la même vidéo reprend à la même position, le temps restant reprend. L'amorce n'est pas consommée. La fenêtre Vitral n'est pas ramenée au premier plan.

### Critères d'acceptation

- [x] Vidéo en cours : elle se fige dès le début de la veille, sans son. La minuterie ne décroche pas pendant la veille.
- [x] Au mouvement : même fichier, même position, temps de rotation restant identique à celui d'avant la veille.
- [x] L'amorce affichée n'est pas devenue le fond en cours. `state.json` inchangé.
- [x] STOP en cours : aucune image n'apparaît, même brièvement. L'écran reste noir. La session n'est pas réveillée.
- [x] Le signal de veille ne ramène pas la fenêtre. Ce n'est pas le réveil d'une seconde instance.
- [x] Vitral fermé : la phase 1 se comporte encore comme avant.
- [ ] Plafond 800 tenu, fmt, clippy, tests et build release verts.

## Bloquée par

- Phase 1
