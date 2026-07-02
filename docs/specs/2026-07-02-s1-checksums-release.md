# S1 — Checksums SHA256 sur les releases

Date : 2026-07-02.
Taille : petit (1 fichier YAML, 1 paragraphe README).

## Contexte

Le binaire `wallpaper-rotator.exe` est distribue directement depuis GitHub
Releases sans signature numerique (voir note SmartScreen dans README.md).
Ajouter un fichier de checksum SHA256 attache a chaque release permet a
l'utilisateur de verifier l'integrite de l'executable telecharge sans
dependre d'un tiers.

## Etat actuel (verifie le 2026-07-02)

Fichier `.github/workflows/release.yml` :

```yaml
- name: Build (release)
  run: cargo build --release

- name: Publier le binaire sur la release
  uses: softprops/action-gh-release@v3
  with:
    files: target/release/wallpaper-rotator.exe
    generate_release_notes: true
```

Le workflow publie uniquement l'exe. Aucun checksum n'est calcule ni attache.

README.md section Telechargement : mentionne l'absence de signature mais ne
fournit pas d'instruction de verification.

## Decisions de design

1. Format du fichier de checksum : une seule ligne
   `HASH *wallpaper-rotator.exe` produite par la commande PowerShell
   `Get-FileHash -Algorithm SHA256`, compatible avec la convention `sha256sum`
   de GNU coreutils (prefixe `*` = mode binaire). Nom du fichier :
   `wallpaper-rotator.exe.sha256`.

2. Etape de calcul : une etape PowerShell inseree apres le build et avant la
   publication, dans le meme job `release` (meme runner, pas de passage
   d'artefact entre jobs). Commande exacte :
   ```powershell
   $hash = (Get-FileHash target/release/wallpaper-rotator.exe -Algorithm SHA256).Hash
   "$hash *wallpaper-rotator.exe" | Out-File -Encoding ascii target/release/wallpaper-rotator.exe.sha256
   ```

3. Publication : les deux fichiers sont passes a la cle `files` de
   `softprops/action-gh-release@v3`, separee par un saut de ligne (syntaxe
   multiligne YAML).

4. README.md : ajouter un paragraphe apres la phrase existante sur SmartScreen,
   dans la section Telechargement, expliquant comment verifier le checksum sous
   PowerShell avec `Get-FileHash`.

5. Pas de test automatisable pour du YAML CI : la verification est la relecture
   du diff et la suite `cargo test` qui reste verte (le workflow n'est pas
   modifie par le code Rust).

---

## Prompt Sonnet autosuffisant — S1

```
Role : developpeur Rust/GitHub Actions pour le projet iwallpaper.

Objectif de session : ajouter un fichier de checksum SHA256 a chaque release
GitHub et documenter la verification dans le README.

Verification du depot avant de commencer :
- Dossier de travail : <session>
- Verifier avec `git remote -v` que le remote pointe vers
  github.com/Sauldu/iwallpaper. Si ce n'est pas le cas, ARRETE et signale-le.
- Verifier avec `git status` qu'il n'y a pas de modifications non commitees
  qui pourraient entrer en conflit.

Fichiers a lire avant de modifier :
- .github/workflows/release.yml (etat actuel du workflow de release)
- README.md (section Telechargement, a partir de la ligne contenant
  "## Telechargement")

Livrables numerotes :

1. Modifier .github/workflows/release.yml :
   Apres l'etape "Build (release)" et avant l'etape
   "Publier le binaire sur la release", inserer une nouvelle etape :

     - name: Calculer le checksum SHA256
       run: |
         $hash = (Get-FileHash target/release/wallpaper-rotator.exe -Algorithm SHA256).Hash
         "$hash *wallpaper-rotator.exe" | Out-File -Encoding ascii target/release/wallpaper-rotator.exe.sha256
       shell: pwsh

   Puis modifier l'etape existante "Publier le binaire sur la release" pour
   attacher les deux fichiers a la release. La cle `files` doit devenir :

     files: |
       target/release/wallpaper-rotator.exe
       target/release/wallpaper-rotator.exe.sha256

2. Modifier README.md :
   Dans la section Telechargement, apres le bloc "Note : l'executable n'est
   pas signe numeriquement..." et avant la section suivante, ajouter un
   paragraphe de verification du checksum. Ce paragraphe doit expliquer que
   chaque release est accompagnee d'un fichier `.sha256` et montrer comment
   verifier sous PowerShell avec la commande `Get-FileHash`. Exemple de
   formulation a adapter :

   > Pour verifier l'integrite du binaire apres telechargement, comparer
   > l'empreinte SHA256 affichee par la commande suivante avec la valeur du
   > fichier `wallpaper-rotator.exe.sha256` joint a la release :
   >
   > ```powershell
   > (Get-FileHash wallpaper-rotator.exe -Algorithm SHA256).Hash
   > ```
   >
   > Les deux valeurs doivent etre identiques (casse non significative).

Contraintes :
- Pas d'emoji dans le code ni dans la documentation.
- L'API publique Rust (fonctions, structs, enums exposes) ne doit pas changer.
- La suite `cargo test` doit rester verte apres les modifications.
- `cargo fmt --all --check` et `cargo clippy --all-targets -- -D warnings`
  doivent rester verts (aucun code Rust modifie ici, mais verifier quand meme).
- Ne modifier que les deux fichiers specifies. Ne commiter rien.

Livrable final :
- Lister les fichiers modifies avec le diff ou le texte final.
- Montrer la sortie de `cargo test` pour confirmer que la suite reste verte.
```
