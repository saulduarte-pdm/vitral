# Idée — Écran d'affichage de la vue compacte (multi-moniteur)

Date : 2026-08-27  
Statut : **brouillon** — idée validée, pas encore planifiée ni implémentée

## Contexte

Vitral positionne la fenêtre compacte en bas à droite de la zone de travail. Depuis
P1-3 (`2026-07-20-p1-3-ancrage-tray-multi-ecran.md`), deux rectangles distincts
coexistent dans `src/app_update/mise_en_page.rs` :

| Rectangle | Source (`src/window.rs`) | Rôle |
|---|---|---|
| **Tray** | `work_area_rect_tray()` — écran qui porte la zone de notification | Ancrage à l'ouverture depuis l'icône tray |
| **Courant** | `work_area_rect_pour_point()` — écran qui contient le centre de la fenêtre | Clamp après auto-resize, hauteur max |

En usage normal, la vue compacte **suit la zone de notification** : masquée puis
rouverte depuis le tray, elle réapparaît au coin bas-droit de l'écran qui porte
l'icône.

## Constat terrain (2026-08-27)

Configuration initiale : **un seul écran**, vue compacte ouverte.

Action : **extension sur un second écran** (le nouvel écran devient le primaire /
écran 1 côté Windows ; la zone de notification migre avec lui).

Résultat observé :

- Les **notifications** et l'ancrage tray se comportent correctement sur le
  **nouvel écran 1**.
- La **vue compacte déjà ouverte** reste sur l'**ancien écran** (devenu écran 2).

Ce décalage est un **effet de bord** du clamp « courant » : tant que la fenêtre
n'est pas masquée puis rouverte depuis le tray, elle reste ancrée sur l'écran où
l'utilisateur l'avait laissée. Ce n'est pas le comportement documenté, mais
l'utilisateur le trouve **utile** : garder la console de régie sur un écran
secondaire pendant que le tray et les notifications vivent sur le primaire.

## Décision produit

Transformer ce bug en **fonctionnalité maîtrisée** : l'utilisateur choisit où la
vue compacte s'affiche quand plusieurs moniteurs sont connectés.

### Modes proposés

| Mode | Comportement | Défaut |
|---|---|---|
| **Suivre la zone de notification** | La vue compacte s'ancre sur l'écran qui porte le tray (comportement P1-3 actuel à l'ouverture ; voir migration ci-dessous). | Oui |
| **Écran fixe** | La vue compacte reste sur l'écran choisi (secondaire, tertiaire, quaternaire…), indépendamment du déplacement de la zone de notification. | Non |

Le mode « écran fixe » formalise le comportement accidentel observé le 2026-08-27,
avec une sélection explicite plutôt qu'un hasard de topologie.

### Périmètre du choix

- **Vue compacte uniquement.** La vue étendue conserve son comportement actuel
  (pleine hauteur de la zone de travail de l'écran courant ; l'utilisateur peut
  toujours la déplacer manuellement).
- Le choix s'applique à l'**ancrage automatique** (ouverture depuis le tray,
  retour depuis masqué) et aux **auto-resize** qui repositionnent la fenêtre.
- Un **déplacement manuel** par l'utilisateur reste possible ; la question est de
  savoir sur quel écran la fenêtre **revient** lors des prochains ancrages.

## Interface (ébauche)

Emplacement probable : **Paramètres** (section affichage ou fenêtre), visible
seulement si `nb_moniteurs > 1`.

Contrôle suggéré :

```
Écran de la vue compacte
  ( ) Suivre la zone de notification
  ( ) Écran fixe : [ Écran 1 ▾ ]
```

Libellés des écrans : reprendre la numérotation Vitral déjà affichée dans la
ligne écran (écran 1, écran 2…), pas les noms Windows, pour rester cohérent avec
le reste de l'UI.

Si le moniteur choisi est débranché ou éteint : **repli sur « suivre la zone de
notification »** pour cette session, avec un retour automatique dès que le
moniteur redevient disponible (ou bascule persistante vers le primaire — à
trancher à l'implémentation ; documenter le choix dans la spec d'implémentation).

## Persistance

Nouveau champ dans `Config` (nom provisoire : `ecran_compact` ou enum dédiée) :

```rust
enum EcranCompact {
    /// Ancrage sur work_area_rect_tray() — défaut.
    SuivreNotification,
    /// Index 0-based du moniteur Vitral (même ordre que wallpaper / ligne écran).
    Fixe(usize),
}
```

Sérialisation JSON rétrocompatible : absence du champ ⇒ `SuivreNotification`.

## Changement de topologie

Cas à couvrir à l'implémentation :

| Événement | Mode « suivre notification » | Mode « écran fixe » |
|---|---|---|
| Branchement d'un nouvel écran | Réancrage tray sur l'écran notification | Fenêtre reste sur l'index choisi s'il existe encore |
| Débranchement de l'écran fixe | — | Repli temporaire (voir ci-dessus) |
| Compact déjà ouverte, notification migre | **À définir** : migration immédiate vers le nouvel écran tray, ou seulement au prochain masquage/ouverture ? Recommandation : migration au prochain ancrage tray explicite, pour ne pas casser un usage en cours sur l'écran secondaire. | Pas de migration |
| Passage compact → étendu → compact | Le mode s'applique au retour en compact | Idem |

## Liens code existant

- Ancrage tray : `src/window.rs` (`work_area_rect_tray`, `tray_anchor_pos_from_rect`)
- Clamp / auto-resize : `src/app_update/mise_en_page.rs`
- Indices moniteurs : `src/wallpaper.rs` (`monitor_rect`, même ordre que la rotation)
- Config : `src/config.rs` (`compact`, `start_expanded` — champs voisins conceptuellement)

Implémentation minimale attendue : une troisième source de rectangle
`work_area_rect_pour_ecran(index)` branchée sur le mode choisi, utilisée à la
place de `work_area_rect_tray()` ou `work_area_rect_pour_point()` selon le
contexte (ancrage tray vs clamp).

## Hors périmètre

- Choix d'écran pour la **vue étendue** (hors déplacement manuel existant).
- DPI mixte par moniteur (rester sur l'approximation actuelle ; chantier séparé).
  Constat terrain 2026-08-30 : vue compacte **étirée** sur écran 1080p vs
  principal ~1440p — voir `2026-08-30-vue-compacte-proportions-multi-ecran.md`.
- Positionnement horizontal (gauche / droite / centre) : le coin bas-droit reste
  la convention Vitral.

## Vérification manuelle (quand implémenté)

1. Mono-écran : aucun réglage visible ; comportement inchangé.
2. Deux écrans, mode « suivre notification » : masquer puis rouvrir depuis le
   tray sur chaque écran — la compacte apparaît au bon coin à chaque fois.
3. Deux écrans, mode « écran fixe » sur l'écran 2 : notifications sur l'écran 1,
   compacte reste sur l'écran 2 après auto-resize et après branchement d'un
   troisième écran.
4. Débrancher l'écran fixe : repli gracieux sans crash ni fenêtre hors écran.

## Suite

- [ ] Valider la question « migration immédiate vs au prochain ancrage » en mode
      « suivre notification » quand la topologie change avec une fenêtre déjà ouverte.
- [ ] Découper en phase PLAN si la console régie (Phase 8+) est stabilisée.
- [ ] Maquette Paramètres si le contrôle ne tient pas dans une ligne.
