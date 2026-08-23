# Filet de reference 0.15.1 - compatibilite persistee

> Livrable de la Phase 1 du chantier de remise en ordre (`docs/PLAN.md`). Aucun
> changement de comportement : cette tranche installe le filet qui rendra
> verifiables les dix-huit tranches suivantes.

## Ce que ce filet garantit

`config.json` et `state.json` produits par la version 0.15.1 doivent rester
lisibles, sans perte ni alteration, par chaque version issue du chantier. Le
regroupement des 73 champs plats en blocs par domaine (volet etat, Phases
10 a 17) ne doit changer ni le nom, ni la profondeur, ni la forme d'aucun
champ persiste.

Le test principal n'est pas une comparaison octet pour octet : `Config::load`
applique des defauts, migre les configs anciennes a champs absents, et
normalise le profil actif (`profil::normaliser`). Un fichier ancien valide
ressort donc legitimement different apres reecriture. La comparaison octet
pour octet est admise en complement, seulement sur des fixtures deja au
format courant et normalisees.

## Fixtures versionnees

`fixtures/persistance-0.15.1/` :

| Fichier | Represente |
|---|---|
| `config-complet.json` | Config actuelle, tous les champs peuples, deja normalisee (`profil_actif` coherent avec `profils`) |
| `config-ancien-champs-absents.json` | Config anterieure a toute feature du chantier : seuls `folders` et `interval_secs` |
| `config-hotkeys-partiels.json` | Generation intermediaire : `hotkeys` present mais sans `previous` ni `window`, plusieurs champs recents absents |
| `state-complet.json` | State actuel, tous les champs peuples, y compris les deux formes de `CleHistorique` (`Favoris` et `Profil(nom)`) |
| `state-ancien-sans-historiques-ni-favoris.json` | State anterieur au chantier historique/favoris : `seen`, `unreadable`, `amorce` seulement |
| `state-tres-ancien-seen-seulement.json` | State le plus ancien couvert : `seen` seul |

Chemins de dossiers fictifs mais realistes (`C:\Users\Utilisateur\Pictures\Fonds`
etc.), aucune donnee personnelle.

## Tests

- `src/config.rs::tests_persistance_0_15_1` (8 tests) et
  `src/state.rs::tests_persistance_0_15_1` (7 tests), modules separes des
  suites unitaires existantes (`mod tests`), pour garder la tracabilite entre
  ce qui teste le comportement de `Config`/`State` et ce qui teste
  specifiquement la compatibilite avec 0.15.1.
- `src/paths.rs::tests::les_deux_fichiers_persistes_gardent_leur_nom_et_leur_dossier`
  echoue si `config.json`, `state.json` ou le dossier `Vitral` changent de nom.

Chaque module de fixtures couvre, par fichier :

1. Chargement sans erreur (verifie aussi que le JSON brut de la fixture est
   syntaxiquement valide, independamment du comportement tolerant de
   `Config::load`/`State::load` face a un fichier corrompu).
2. Assertions semantiques champ par champ sur la fixture complete.
3. Migration non destructive : les champs presents dans une fixture ancienne
   sont preserves verbatim, les champs absents portent leur defaut documente.
4. Cycle sauvegarde puis rechargement : egalite semantique (normalisee), pas
   octet pour octet, entre le premier chargement et le rechargement.
5. Canari d'ensemble de cles JSON code en dur (`Config` et `Hotkeys` /
   `State`) : echoue si un champ est renomme, supprime ou deplace. Complete
   par des assertions de FORME (`is_array`/`is_object`/`is_string`) sur les
   champs non scalaires, pour detecter une imbrication nouvelle qu'un simple
   controle de noms ne verrait pas.
6. Comparaison octet pour octet sur `config-complet.json` uniquement (seule
   fixture deja normalisee) ; comparaison structurelle (`serde_json::Value`)
   sur `state-complet.json`, `State::save` ecrivant du JSON compact et la
   fixture etant en pretty-print pour la lisibilite en revue.

## Verification a date (2026-08-17, avant toute autre tranche)

- `cargo test` : 564 tests, 0 echec (548 avant cette tranche + 16 nouveaux :
  8 `config.rs`, 7 `state.rs`, 1 `paths.rs`).
- `cargo clippy --all-targets` : aucun warning, existant ou nouveau.
- `cargo fmt --check` : propre.

## A l'usage des tranches suivantes

Chaque tranche du volet etat (Phases 10 a 17) doit relancer cette suite sans
modifier les fixtures ni les canaris de cles - c'est le critere d'acceptation
explicite du plan ("les tests de compatibilite persistee passent sans
modification des fichiers de reference"). Si un canari echoue legitimement
(renommage volontaire d'un champ, ce qui est hors perimetre du chantier en
cours mais pourrait arriver plus tard), la procedure est : mettre a jour la
liste de cles attendues ET ajouter un test de migration explicite pour
l'ancien nom, jamais l'un sans l'autre.

Voir aussi :
- `docs/baselines/2026-08-17-lignes-production.md` (etat des lieux du
  plafond de 800 lignes).
- `docs/baselines/2026-08-17-empreinte-au-repos.md` (protocole et mesure de
  reference de l'empreinte au repos).
