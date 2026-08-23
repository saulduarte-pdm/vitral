# Design : tray plat et rangée d’actions par écran

Date : 2026-08-23. Décisions validées avec l’utilisateur dans la session
de cadrage (companion visuel + chat).

## Objectif

Le menu de la zone de notification est trop long : il mélange lecture
globale et actions indexées par écran (seek × 3, ban, historique, favori).
On le ramène à une liste courte d’actions globales. Les boutons par écran
deviennent une rangée dans la fenêtre (vue compacte et vue étendue).

## Décisions validées

- Le tray n’expose plus aucune action par écran. Pas de sous-menu « Écrans »,
  pas de popup egui, pas de rangée simulée via `MFT_MENUBARBREAK` / HMENU.
- « Ouvrir la fenêtre » disparaît : l’en-tête Vitral ouvre déjà la fenêtre.
- « Revoir en cours » disparaît du tray (déjà dans la fenêtre).
- Suivant / précédent du tray restent globaux (tous les écrans).
- Profils ▸ et Écran noir restent dans le tray.
- Sur chaque écran actif, une rangée unique, identique en compact et en
  étendu : `🖥 N` · durée · ☆ · ⊘ · −10 · −1 · +1 · +10.
- ☆ et ⊘ sont des icônes seules, avec tooltip. L’historique reste dans la
  revue étendue uniquement (pas sur la ligne compacte, pas dans le tray).
- −10 min est nouveau (aujourd’hui : −1, +1, +10 seulement).
- Implémentation chirurgicale : pas d’extraction de widget `ligne_ecran`.

## Tray

Ordre fixe :

1. Vitral (ouvre la fenêtre, inchangé)
2. séparateur
3. Démarrer / Arrêter
4. Fond suivant
5. Fond précédent
6. Pause
7. séparateur
8. Profils ▸ (construction actuelle inchangée)
9. séparateur
10. Écran noir
11. Quitter

À retirer de `src/tray.rs` : items dynamiques seek / ban / historique /
favori, leur reconstruction à chaque changement d’écrans actifs, et les
variantes `TrayAction` correspondantes (`Seek`, `ToggleBan`, `Historique`,
`Favori`). Le filtrage des écrans actifs ne déclenche plus de rebuild
natif du menu pour ces groupes.

## Rangée écran (`src/ui_bas.rs`)

Le bloc existant (libellé écran, durée, −1 / +1 / +10) s’enrichit. Compact
et étendu passent déjà par ce bloc : un seul dessin.

Ordre, gauche à droite :

| Contrôle | Rôle |
| --- | --- |
| 🖥 N | identifiant d’écran, inchangé |
| durée | inchangé ; placeholder hors vidéo |
| ☆ | bascule favori du fond courant |
| ⊘ | bascule ban du fond courant |
| −10 | seek −600 s |
| −1 | seek −60 s |
| +1 | seek +60 s |
| +10 | seek +600 s |

Comportement :

- ☆ / ⊘ : tooltips traduits (ajouter/retirer des favoris, bannir/débannir).
  L’étoile reflète l’état favori (plein / doré si déjà favori). Handlers
  existants : `basculer_favori_ecran`, `basculer_ban_ecran`. Ban : même
  sémantique qu’aujourd’hui (vidéo → remplacer, image → laisser). Favori :
  annotation seule, pas de changement d’affichage.
- Seeks : gris hors vidéo et hors bornes, via `seek_possible` / `recul_possible`.
  −10 utilise la même règle que +10 avec 600 s. Handler existant :
  `seek_video_on`.
- Pas de fond / écran noir : ☆, ⊘ et les quatre seeks inactifs.
- Image (pas de vidéo) : seeks gris ; ☆ et ⊘ restent actifs.
- La revue étendue conserve Ouvrir, Bannir, Corbeille, historique. Le ban
  de la revue et celui de la rangée coexistent (deux contextes).
- Si la fenêtre est trop étroite, egui passe la rangée à la ligne : on ne
  masque aucun bouton.

i18n : tooltips ☆ / ⊘ et libellé −10 dans les six langues déjà supportées.

## Tests

- `seek_specs`, `ban_specs`, `favoris_specs` et les helpers d’historique
  tray ne construisent plus le menu racine. Leurs tests actuels figent
  le contenu du tray : les retirer ou les réécrire. Si les helpers
  disparaissent avec les items, leurs tests disparaissent.
- Rangée : les six actions sont présentes, dans cet ordre. Seeks désactivés
  sans vidéo. −10 suit `seek_possible` comme +10.
- Pas de test GDI / menu natif.

## Hors périmètre

- Mini-fenêtre egui ancrée au tray.
- Rangée de boutons dans un HMENU (colonnes Win32).
- Historique dans le tray ou sur la ligne compacte.
- Contrôle par écran (dossiers liés à un écran, P4 gelé).
- Miniatures dans la revue (P2 abandonné).
- Sortir COM / mpv du thread UI (chantier latence, déjà partiellement
  traité par ailleurs).
- Changement du comportement de rotation, hors le seek −10.

## Approche d’implémentation

Chirurgicale. Une PR. Brancher les handlers déjà présents sur la rangée ;
supprimer le chemin dynamique du tray. Ne pas extraire un composant tant
que cette rangée n’a pas de second appelant.
