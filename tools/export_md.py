#!/usr/bin/env python3
"""Exporte le code d'un projet Rust en un document Markdown destine a la lecture par une IA.

Script autonome (aucune dependance hors bibliotheque standard) et generique :
le copier tel quel a la racine d'un autre projet Rust suffit, il se configure
depuis Cargo.toml et git.

Usage courant :

    python tools/export_md.py                  # export par defaut -> code_export.md
    python tools/export_md.py --docs           # ajoute docs/ (specs, notes)
    python tools/export_md.py --no-tests       # ecarte tests/ et benches/
    python tools/export_md.py --split 120000   # decoupe en parties de ~120k tokens
    python tools/export_md.py --list           # liste seulement les fichiers retenus
    python tools/export_md.py --stdout         # ecrit sur la sortie standard

Choix de format, orientes lecture par une IA :
- un seul document, ordre stable et deterministe (pas de dependance a l'ordre du
  systeme de fichiers) ;
- chemins toujours relatifs a la racine du projet, repetes DANS le bloc de code :
  une IA qui cite un extrait retrouve le fichier meme si le titre a defile ;
- arborescence puis index chiffre avant le code, pour que le plan soit connu avant
  d'attaquer le detail ;
- barrieres de bloc de code calculees pour ne jamais etre cassees par le contenu ;
- aucune numerotation de ligne : elle gonfle la consommation de jetons et gene les
  citations exactes, l'IA compte les lignes elle-meme si besoin.
"""

from __future__ import annotations

import argparse
import datetime as _dt
import os
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path

# --- Configuration par defaut -------------------------------------------------

# Fichiers indispensables pour comprendre le projet sans lire le code : manifeste,
# verrouillage de la chaine d'outils, configuration de compilation, consignes.
FICHIERS_RACINE = [
    "Cargo.toml",
    "build.rs",
    "rust-toolchain.toml",
    "rust-toolchain",
    "rustfmt.toml",
    "clippy.toml",
    "deny.toml",
    ".cargo/config.toml",
    "README.md",
    "CLAUDE.md",
    "AGENTS.md",
]

# Repertoires de code, dans l'ordre ou ils sont exportes.
DOSSIERS_CODE = ["src", "tests", "benches", "examples"]

# Dossiers a ne jamais parcourir.
DOSSIERS_EXCLUS = {
    ".git",
    ".github",
    ".idea",
    ".vscode",
    "target",
    "node_modules",
    "__pycache__",
    ".venv",
    "venv",
    "dist",
    "build",
}

# Extensions considerees comme du code ou de la configuration lisible.
EXTENSIONS = {
    ".rs": "rust",
    ".toml": "toml",
    ".md": "markdown",
    ".json": "json",
    ".yml": "yaml",
    ".yaml": "yaml",
    ".ron": "ron",
    ".py": "python",
    ".ps1": "powershell",
    ".sh": "bash",
    ".rc": "text",
    ".txt": "text",
}

# Un fichier plus gros que cela est probablement une ressource, pas du code.
TAILLE_MAX_PAR_DEFAUT = 400_000

# Approximation usuelle pour un code source latin : 1 jeton pour 4 caracteres.
CARACTERES_PAR_JETON = 4


@dataclass
class Fichier:
    """Un fichier retenu pour l'export."""

    chemin: Path  # absolu
    relatif: str  # relatif a la racine, separateurs POSIX
    contenu: str
    lignes: int

    @property
    def langage(self) -> str:
        return EXTENSIONS.get(self.chemin.suffix.lower(), "text")

    @property
    def jetons(self) -> int:
        return len(self.contenu) // CARACTERES_PAR_JETON


# --- Collecte -----------------------------------------------------------------


def racine_projet(depart: Path) -> Path:
    """Remonte jusqu'au dossier contenant Cargo.toml (ou .git a defaut)."""
    for dossier in [depart, *depart.parents]:
        if (dossier / "Cargo.toml").is_file():
            return dossier
    for dossier in [depart, *depart.parents]:
        if (dossier / ".git").exists():
            return dossier
    return depart


def commande(args: list[str], cwd: Path) -> str:
    """Sortie d'une commande externe, chaine vide si elle echoue ou est absente."""
    try:
        r = subprocess.run(args, cwd=cwd, capture_output=True, text=True, timeout=15)
    except (OSError, subprocess.SubprocessError):
        return ""
    return r.stdout.strip() if r.returncode == 0 else ""


def lire(chemin: Path, taille_max: int) -> str | None:
    """Contenu texte d'un fichier, ou None s'il est binaire ou trop gros."""
    try:
        if chemin.stat().st_size > taille_max:
            return None
        brut = chemin.read_bytes()
    except OSError:
        return None
    if b"\x00" in brut:
        return None
    try:
        texte = brut.decode("utf-8")
    except UnicodeDecodeError:
        return None
    # Normalise les fins de ligne : un export Windows lu par une IA n'a aucun
    # besoin des retours chariot, qui bruitent les diffs et les citations.
    return texte.replace("\r\n", "\n").replace("\r", "\n")


def collecter(racine: Path, opts: argparse.Namespace) -> list[Fichier]:
    """Fichiers retenus, dans un ordre stable : racine, puis code, puis docs."""
    candidats: list[Path] = []

    for nom in FICHIERS_RACINE:
        p = racine / nom
        if p.is_file():
            candidats.append(p)

    dossiers = list(DOSSIERS_CODE)
    if opts.no_tests:
        dossiers = [d for d in dossiers if d not in ("tests", "benches")]
    if opts.docs:
        dossiers.append("docs")
    for nom in opts.inclure or []:
        dossiers.append(nom)

    for nom in dossiers:
        base = racine / nom
        if not base.is_dir():
            continue
        for chemin in sorted(base.rglob("*")):
            if not chemin.is_file():
                continue
            if any(part in DOSSIERS_EXCLUS for part in chemin.relative_to(racine).parts):
                continue
            if chemin.suffix.lower() not in EXTENSIONS:
                continue
            candidats.append(chemin)

    fichiers: list[Fichier] = []
    vus: set[Path] = set()
    for chemin in candidats:
        resolu = chemin.resolve()
        if resolu in vus:
            continue
        vus.add(resolu)
        contenu = lire(chemin, opts.max_bytes)
        if contenu is None:
            continue
        relatif = chemin.relative_to(racine).as_posix()
        if any(motif in relatif for motif in (opts.exclure or [])):
            continue
        fichiers.append(
            Fichier(
                chemin=chemin,
                relatif=relatif,
                contenu=contenu,
                lignes=contenu.count("\n") + (0 if contenu.endswith("\n") else 1),
            )
        )
    return fichiers


# --- Rendu --------------------------------------------------------------------


def barriere(contenu: str) -> str:
    """Barriere de bloc de code assez longue pour ne pas etre fermee par le contenu.

    Un fichier Markdown embarque (docs/) contient lui-meme des ```, et une
    barriere de trois accents graves y couperait le bloc en plein milieu :
    l'IA verrait alors du code interprete comme de la prose.
    """
    plus_longue = 0
    for ligne in contenu.split("\n"):
        depouille = ligne.lstrip()
        if depouille.startswith("`"):
            plus_longue = max(plus_longue, len(depouille) - len(depouille.lstrip("`")))
    return "`" * max(3, plus_longue + 1)


def arborescence(fichiers: list[Fichier]) -> str:
    """Arborescence simple des fichiers retenus, indentee par profondeur."""
    lignes: list[str] = []
    dossiers_vus: set[str] = set()
    for f in fichiers:
        parts = f.relatif.split("/")
        for i in range(len(parts) - 1):
            prefixe = "/".join(parts[: i + 1])
            if prefixe not in dossiers_vus:
                dossiers_vus.add(prefixe)
                lignes.append(f"{'    ' * i}{parts[i]}/")
        lignes.append(f"{'    ' * (len(parts) - 1)}{parts[-1]}")
    return "\n".join(lignes)


def entete(racine: Path, fichiers: list[Fichier], partie: int, total_parties: int) -> str:
    """En-tete du document : identite du projet, etat git, mode d'emploi."""
    nom = racine.name
    version = ""
    manifeste = racine / "Cargo.toml"
    if manifeste.is_file():
        for ligne in manifeste.read_text(encoding="utf-8", errors="replace").splitlines():
            if ligne.strip().startswith("name") and not nom:
                nom = ligne.split("=", 1)[1].strip().strip('"')
            if ligne.strip().startswith("version") and not version:
                version = ligne.split("=", 1)[1].strip().strip('"')
                break

    commit = commande(["git", "rev-parse", "--short", "HEAD"], racine)
    branche = commande(["git", "rev-parse", "--abbrev-ref", "HEAD"], racine)
    sale = commande(["git", "status", "--porcelain"], racine)
    etat_git = "inconnu (hors depot git)"
    if commit:
        etat_git = f"{branche} @ {commit}" + (" (arbre de travail modifie)" if sale else " (arbre propre)")

    jetons = sum(f.jetons for f in fichiers)
    lignes_total = sum(f.lignes for f in fichiers)
    date = _dt.datetime.now().strftime("%Y-%m-%d %H:%M")

    suffixe_partie = f" (partie {partie}/{total_parties})" if total_parties > 1 else ""

    return f"""# Code source du projet `{nom}`{suffixe_partie}

| Champ | Valeur |
| --- | --- |
| Projet | `{nom}`{f" version {version}" if version else ""} |
| Etat git | {etat_git} |
| Export genere le | {date} |
| Fichiers dans cette partie | {len(fichiers)} |
| Lignes | {lignes_total} |
| Jetons estimes | ~{jetons} |

## Comment lire ce document

Ce document est un export integral et automatique du code du projet. Il contient
le code source ET les fichiers de configuration necessaires pour le comprendre
sans acces au depot.

- Chaque fichier apparait une seule fois, sous un titre de niveau 2 portant son
  chemin relatif a la racine du projet.
- La premiere ligne de chaque bloc de code repete ce chemin en commentaire : une
  citation d'extrait reste donc toujours rattachable a son fichier.
- L'index ci-dessous donne la taille de chaque fichier ; l'arborescence donne la
  structure. Les lire avant le code evite de deduire l'architecture du projet a
  partir du premier fichier rencontre.
- Rien n'a ete resume ni tronque : ce qui n'est pas ici n'existe pas dans
  l'export (ressources binaires, dossier `target`, dependances externes).
"""


def rendre(racine: Path, fichiers: list[Fichier], partie: int, total_parties: int) -> str:
    """Document Markdown complet pour une partie."""
    morceaux = [entete(racine, fichiers, partie, total_parties)]

    morceaux.append("## Arborescence\n\n```\n" + arborescence(fichiers) + "\n```\n")

    index = ["## Index des fichiers\n", "| Fichier | Lignes | Jetons estimes |", "| --- | ---: | ---: |"]
    for f in fichiers:
        index.append(f"| `{f.relatif}` | {f.lignes} | ~{f.jetons} |")
    morceaux.append("\n".join(index) + "\n")

    morceaux.append("---\n")

    for f in fichiers:
        b = barriere(f.contenu)
        commentaire = f"# {f.relatif}" if f.langage in ("python", "yaml", "toml", "bash", "powershell") else f"// {f.relatif}"
        if f.langage == "markdown":
            commentaire = f"<!-- {f.relatif} -->"
        corps = f.contenu if f.contenu.endswith("\n") else f.contenu + "\n"
        morceaux.append(
            f"## `{f.relatif}`\n\n"
            f"{b}{f.langage}\n"
            f"{commentaire}\n"
            f"{corps}"
            f"{b}\n"
        )

    return "\n".join(morceaux)


def decouper(fichiers: list[Fichier], jetons_max: int) -> list[list[Fichier]]:
    """Repartit les fichiers en parties d'au plus `jetons_max` jetons estimes.

    Un fichier n'est jamais coupe en deux : une partie peut donc depasser la
    limite si un seul fichier suffit a la franchir. Couper au milieu d'une
    fonction couterait plus a la comprehension que le depassement.
    """
    if jetons_max <= 0:
        return [fichiers]
    parties: list[list[Fichier]] = []
    courante: list[Fichier] = []
    cumul = 0
    for f in fichiers:
        if courante and cumul + f.jetons > jetons_max:
            parties.append(courante)
            courante, cumul = [], 0
        courante.append(f)
        cumul += f.jetons
    if courante:
        parties.append(courante)
    return parties


# --- Point d'entree -----------------------------------------------------------


def main() -> int:
    p = argparse.ArgumentParser(
        description="Exporte le code d'un projet Rust en Markdown pour lecture par une IA.",
        formatter_class=argparse.RawDescriptionHelpFormatter,
    )
    p.add_argument("--root", type=Path, default=None, help="racine du projet (defaut : deduite de Cargo.toml)")
    p.add_argument("--out", type=Path, default=None, help="fichier de sortie (defaut : code_export.md a la racine)")
    p.add_argument("--docs", action="store_true", help="inclut le dossier docs/")
    p.add_argument("--no-tests", action="store_true", help="exclut tests/ et benches/")
    p.add_argument("--inclure", action="append", metavar="DOSSIER", help="dossier supplementaire a exporter (repetable)")
    p.add_argument("--exclure", action="append", metavar="MOTIF", help="ecarte les chemins contenant ce motif (repetable)")
    p.add_argument("--split", type=int, default=0, metavar="JETONS", help="decoupe en parties d'au plus N jetons estimes")
    p.add_argument("--max-bytes", type=int, default=TAILLE_MAX_PAR_DEFAUT, help="ignore les fichiers plus gros (octets)")
    p.add_argument("--list", action="store_true", help="liste les fichiers retenus et sort")
    p.add_argument("--stdout", action="store_true", help="ecrit sur la sortie standard au lieu d'un fichier")
    opts = p.parse_args()

    racine = (opts.root or racine_projet(Path.cwd())).resolve()
    if not racine.is_dir():
        print(f"racine introuvable : {racine}", file=sys.stderr)
        return 2

    fichiers = collecter(racine, opts)
    if not fichiers:
        print("aucun fichier retenu : mauvaise racine, ou projet vide", file=sys.stderr)
        return 1

    if opts.list:
        for f in fichiers:
            print(f"{f.relatif}  ({f.lignes} lignes, ~{f.jetons} jetons)")
        print(f"\n{len(fichiers)} fichiers, ~{sum(f.jetons for f in fichiers)} jetons estimes")
        return 0

    parties = decouper(fichiers, opts.split)

    if opts.stdout:
        for i, lot in enumerate(parties, 1):
            sys.stdout.write(rendre(racine, lot, i, len(parties)))
        return 0

    sortie = opts.out or (racine / "code_export.md")
    sortie = sortie if sortie.is_absolute() else racine / sortie
    sortie.parent.mkdir(parents=True, exist_ok=True)

    for i, lot in enumerate(parties, 1):
        cible = sortie if len(parties) == 1 else sortie.with_name(f"{sortie.stem}-{i}{sortie.suffix}")
        cible.write_text(rendre(racine, lot, i, len(parties)), encoding="utf-8")
        print(f"ecrit {cible} : {len(lot)} fichiers, ~{sum(f.jetons for f in lot)} jetons estimes")

    return 0


if __name__ == "__main__":
    raise SystemExit(main())
