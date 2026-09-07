# Spec — Saisir l'intervalle au clavier (clic sur le chiffre)

**Date :** 2026-09-07
**Statut :** prêt à implémenter, hors sprint jusqu'à ouverture explicite
**Idée amont :** [`2026-08-30-intervalle-saisie-clavier.md`](2026-08-30-intervalle-saisie-clavier.md)
**Prérequis :** gabarit compact / étendu **figé** (lots A–E du 2026-09-07 livrés). Le pied INTERVALLE ± a survécu.

## 0. Décisions prises

| Question | Décision |
|---|---|
| Où cliquer ? | Le **chiffre** `N s` dans le cadre INTERVALLE, compact **et** étendu. Pas le mot « Intervalle », pas les ±. |
| Même donnée | `config.interval_secs` unique. Compact et étendu partagent le même contrôle (deux appels, un helper). |
| Valider | **Entrée** ou **perte de focus** → parse, clamp `max(MIN_INTERVAL_SECS)`, `persist()`. |
| Annuler | **Échap** restaure `interval_input` depuis `interval_secs` **sans** persist. Même esprit que la capture de raccourci. |
| ± pendant la saisie | Les ± **committent** d'abord la valeur tapée (si parse OK) puis appliquent `bump_interval`. Si parse KO, ± ignore le brouillon et bump la valeur persistée. |
| Plancher | Inchangé : `MIN_INTERVAL_SECS = 1`. Pas de plafond nouveau. |
| Presets session | Hors périmètre (Avancé / C6). |
| Code mort `ui_champ_intervalle` | **Réemployer la logique** (parse + resync), pas coller le widget Paramètres tel quel : le pied actuel a un cadre surface + `texte_median` + ±. Extraire un helper pied, puis retirer `#[allow(dead_code)]` de `ui_champ_intervalle` / `largeur_champ_intervalle` **s'ils** deviennent le cœur du helper ; sinon les supprimer dans le même commit s'ils n'ont plus d'appelant. |

## Problème

Passer de 300 s à 1 s (ou taper 45) n'est possible qu'avec ±. C'est pénible. La demande : cliquer `N s` et taper.

## Cible

```
INTERVALLE  [ 45 s ]  −  +
                 ↑
            clic → champ
```

- Au repos : libellé `"{n} {LabelSecondes}"` comme aujourd'hui (`bande_pied` compact, `cadre_intervalle` étendu).
- Clic sur ce libellé : `TextEdit` centré, police mono (`FONT_MONO_SMALL` / équivalent pied), largeur via `largeur_valeur_intervalle` (déjà dans `src/ds/widgets.rs`).
- Le cadre, les ±, Vue étendue / engrenage / Quitter **ne bougent pas**. Boîtes `PIED_H` / `PIED_ETENDU_H` inchangées.

## Comportement détaillé

1. Flag `saisie_intervalle: bool` dans `InterfaceState` (défaut false). `interval_input` existe déjà (`RotationState`) et est tenu à jour par `bump_interval`.
2. Clic sur la valeur → `saisie_intervalle = true`, focus le `TextEdit`, `interval_input = interval_secs.to_string()`.
3. Entrée ou `lost_focus` :
   - parse `u64` OK → `interval_secs = v.max(MIN_INTERVAL_SECS)`, persist, `saisie_intervalle = false` ;
   - parse KO (vide, lettres) → pas de persist, resync `interval_input` depuis `interval_secs`, `saisie_intervalle = false`.
4. Échap : comme parse KO, **sans** passer par persist. Ne pas fermer la revue ni le flyout : consommer la touche seulement si `saisie_intervalle` (garde analogue à `capturing` dans `revue.rs`).
5. Clic ailleurs dans la fenêtre = perte de focus = règle 3.
6. `bump_interval` (`src/ui_bas/compact.rs`, et le duplicat étendu s'il existe encore) : si saisie en cours, tenter le commit du brouillon puis delta ; toujours écrire `interval_input`.

**i18n :** aucune clé nouvelle. `TitreIntervalle` / `LabelSecondes` inchangés.

## Fichiers

- Modifier : `src/ui_bas/compact.rs` (`bande_pied`), `src/ui_bas/etendu.rs` (`cadre_intervalle`), helper partagé (éviter deux copies du TextEdit).
- Modifier : `src/app_interface.rs` + constructeurs `src/main.rs`, `src/app_update/tests_support.rs` (nouveau champ).
- Modifier ou supprimer : `src/ui.rs` (`ui_champ_intervalle`, `largeur_champ_intervalle`).
- Relire : `src/config.rs` (`MIN_INTERVAL_SECS`, `Config::load` clamp déjà en place).

## Tests

- Parse : `"45"` → 45 ; `"0"` → 1 ; `"abc"` → valeur précédente.
- Échap : brouillon abandonné, `interval_secs` inchangé, pas d'appel persist (spy / compteur si le test le permet ; sinon test du helper pur `decider_saisie_intervalle`).
- Extraire la décision en fonction pure si le câblage UI est trop collé à egui :

```text
enum FinSaisie { Valider(u64), Annuler }
fn fin_saisie(brouillon: &str, actuel: u64, min: u64) -> FinSaisie
```

- Layout : le cadre pied tient encore dans `COMPACT_W` (test d'encombrement voisin de `transport_tient_dans_le_compact`).

## Recette manuelle

1. Compact : clic sur `300 s` → taper `12` → Entrée → persist, ± autour de 12.
2. Échap au milieu de `99` → retour à 12.
3. Étendu : même geste, même valeur.
4. ± pendant le champ ouvert : la valeur tapée (si valide) est prise puis bumpée.
5. Six langues : le suffixe `s` / `秒` / `से` reste hors du champ (on n'édite que le nombre).

## Hors périmètre

- Changer `MIN_INTERVAL_SECS`.
- Champ intervalle dans Paramètres.
- Presets, intervalles par profil au-delà de `intervalles_session` déjà là.
- Refonte du pied.

## Critères d'acceptation

- [ ] Clic sur `N s` (compact et étendu) ouvre un champ ; Entrée persiste ; Échap annule.
- [ ] Valeur `< 1` clampée à 1. Saisie invalide = valeur précédente.
- [ ] Les ± restent et persistent.
- [ ] Hauteur / largeur des boîtes pied inchangées.
- [ ] Recette sur binaire recompilé du HEAD.

## Relance

Le pied ± est le bon endroit (`bande_pied`, `cadre_intervalle`). Ne pas réactiver `ui_bas/pied.rs` (module dormant, spec code dormant lot 3).
