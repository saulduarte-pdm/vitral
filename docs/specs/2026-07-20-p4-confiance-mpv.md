# P4 — Confiance dans mpv.exe (verification d'integrite au runtime)

Date : 2026-07-20. Chantier issu du backlog d'audit (`vitral_audit_synthesis.md`,
priorite P0/P1 numero 4 : « Reduire le risque de substitution locale de
`mpv.exe` par une verification runtime ou une alerte explicite »).

## Constat verifie sur le code le 2026-07-20

`src/video.rs:257`, `mpv_path()` resout `current_exe() -> parent() ->
join("mpv.exe")` et ne teste que `.exists()`. Le binaire trouve est ensuite
lance tel quel (`src/video.rs:327`, `Command::new(mpv).args(&args).spawn()`).
Aucune verification d'integrite, de provenance ni de signature.

Cote release (`.github/workflows/release.yml:30-52`), la chaine est en revanche
solide : l'archive mpv est epinglee par URL et par SHA256, le workflow echoue
si l'empreinte differe, et `mpv.exe` en est extrait pour etre livre dans le zip.
**mpv.exe est donc fourni par la release**, pas telecharge par l'utilisateur.
Mais le workflow ne calcule et ne publie que l'empreinte de `vitral.exe`
(`release.yml:24-28`) ; celle du `mpv.exe` extrait n'existe nulle part.

`README.md:325-328` documente deja honnetement la limite (« sans verification
d'integrite a l'execution »). Ce chantier remplace cette note par un mecanisme.

## Contrainte qui structure la decision

Deux populations d'utilisateurs, incompatibles avec une regle unique :

| Population | Origine de mpv.exe | Empreinte attendue |
|---|---|---|
| Zip de release | Archive epinglee par la CI | Deterministe, connaissable au build |
| Compilation depuis les sources (`README.md:320`) | Fournie par l'utilisateur | Inconnue par construction |

Consequence directe : **toute verification bloquante est exclue**. Elle casserait
les builds depuis les sources et transformerait toute mise a jour manuelle de
mpv en panne. La piste Authenticode est egalement ecartee : les builds
shinchiro utilises par la CI ne sont pas signes.

Le chantier livre donc de la **verifiabilite**, pas du blocage : l'utilisateur
obtient un signal explicite, et decide.

## Decision de comportement

Quatre etats, non bloquants dans tous les cas :

| Etat | Condition | Traitement |
|---|---|---|
| `Conforme` | Empreinte de reference presente et egale a l'empreinte calculee | Ligne d'information dans le log diag, affichage neutre en Parametres |
| `NonConforme` | Empreinte de reference presente et differente | Ligne d'alerte dans le log diag, bandeau d'avertissement visible en Parametres. **La video se lance quand meme.** |
| `Inconnu` | Aucune empreinte de reference (build depuis les sources) | Affichage de l'empreinte calculee seule, sans jugement |
| `Indisponible` | Echec de lecture ou de hachage du fichier | Etat affiche tel quel, aucune alerte |

Justification du non-bloquant sur `NonConforme` : l'esprit du produit est
portable et local ; refuser le lancement video transformerait une mise a jour
legitime de mpv en regression fonctionnelle silencieuse. L'utilisateur averti
peut agir ; l'utilisateur non averti garde un produit qui fonctionne.

## Chaine de confiance

L'empreinte de reference est **compilee dans `vitral.exe`** via
`option_env!("VITRAL_MPV_SHA256")`, pas lue depuis un fichier voisin. Un fichier
`mpv.exe.sha256` pose a cote du binaire serait remplacable par le meme attaquant
qui remplace `mpv.exe` : la reference doit vivre dans un binaire dont
l'empreinte est elle-meme publiee (`vitral.exe.sha256`, deja produit par la CI).

Cela impose de **reordonner le workflow de release** : aujourd'hui `cargo build`
tourne avant le telechargement de mpv, donc l'empreinte n'est pas connue au
moment du build. Nouvel ordre : telecharger et verifier l'archive mpv, extraire
`mpv.exe`, calculer son empreinte, l'exporter dans l'environnement, puis
construire.

Piege associe : `option_env!` est evalue a la compilation, et cargo ne
reconstruit pas sur simple changement d'une variable d'environnement. `build.rs`
doit emettre `cargo:rerun-if-env-changed=VITRAL_MPV_SHA256`.

## Cout et sobriete

Le hachage de `mpv.exe` (environ 40 Mo) coute de l'ordre de 100 a 200 ms. La
contrainte MAO interdit de le faire au demarrage, par frame, ou sur le chemin
chaud de lancement video.

Regle retenue : calcul **une seule fois par execution, en tache de fond**,
declenche au premier lancement video. Le resultat est stocke et partage avec
l'UI ; la page Parametres le consulte sans jamais le recalculer. Lecture en
flux par tampon, jamais de chargement integral du fichier en memoire.

## Choix technique : crate sha2

Le projet fait du Win32 direct partout, mais toujours faute d'alternative. Ici
il en existe une. Une implementation SHA256 maison au-dessus de BCrypt/CNG
represente plusieurs dizaines de lignes d'`unsafe` ou une erreur discrete
(taille de tampon, objet de hachage non finalise) produit une empreinte fausse,
donc soit une fausse alerte, soit une fausse confiance. Sur une fonctionnalite
de securite, la correction evidente prime : `sha2` est pur Rust, largement
audite, et son poids est negligeable devant les 40 Mo de mpv.

## Livrables (trois lots, valides l'un apres l'autre)

### Lot 1 — Coeur testable

1. `Cargo.toml` : dependance `sha2`.
2. `build.rs` : `cargo:rerun-if-env-changed=VITRAL_MPV_SHA256`.
3. `src/mpv_integrite.rs` : enum `EtatIntegriteMpv`, fonction **pure**
   `evaluer(attendu: Option<&str>, calcule: Option<&str>) -> EtatIntegriteMpv`
   (comparaison hexadecimale insensible a la casse et aux espaces de bord), et
   fonction d'IO `calculer_sha256(chemin) -> Option<String>` en lecture par
   tampon.
4. Tests unitaires exhaustifs sur `evaluer` (les quatre etats, casse mixte,
   espaces) et un test sur `calculer_sha256` avec un fichier temporaire de
   contenu connu.

### Lot 2 — Cablage UI et i18n

5. Champ partage dans `App`, calcul en tache de fond au premier lancement video
   (`src/app_media.rs:217`), sans recalcul ulterieur.
6. Affichage dans `src/ui_parametres.rs` : etat, empreinte calculee, empreinte
   attendue ; bandeau d'avertissement si `NonConforme`.
7. Cles i18n fr et en.

### Lot 3 — CI et documentation

8. `.github/workflows/release.yml` : reordonnancement, export de
   `VITRAL_MPV_SHA256`, publication d'un asset `mpv.exe.sha256`.
9. `README.md` : remplacement de la note de confiance actuelle
   (lignes 325-328) par la description du mecanisme.
10. `CHANGELOG.md`.

## Hors perimetre (assume et documente)

- Aucun blocage du lancement video, quel que soit l'etat (voir justification).
- Aucune verification de signature Authenticode (builds mpv non signes).
- Aucune verification des DLL ou fichiers annexes eventuels : seul `mpv.exe`
  est couvert, c'est le seul binaire que l'application execute.
- Aucun telechargement ni acces reseau : le produit reste hors ligne.

## Verification manuelle (non automatisable)

- Build depuis les sources : etat `Inconnu`, empreinte affichee, aucune alerte.
- Build avec `VITRAL_MPV_SHA256` correct : etat `Conforme`.
- Meme build, `mpv.exe` remplace par un autre binaire : etat `NonConforme`,
  bandeau visible, et **la video se lance malgre tout**.
- `mpv.exe` absent : comportement inchange, message « mpv.exe introuvable ».
