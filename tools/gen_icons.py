"""Genere toutes les icones de l'application : un V en deux verres sur un carreau violet.

Chaque taille est redessinee, jamais reduite depuis une autre : les plombs du
vitrail disparaissent sous 40 px, ou ils brouilleraient le V.

Sorties, dans assets/ :
- icon.ico              executable et raccourcis, 16 a 256 px, entrees PNG
- icon.png              256 px, visuels de la page GitHub (docs/img)
- icon-64.rgba          fenetre (barre des taches, Alt-Tab)
- stitch/app-64.rgba    vignette dans l'interface
- menu/app-16.rgba      en-tete du menu de la zone de notification
- tray-active-32.rgba   zone de notification, rotation en marche
- tray-pause-32.rgba    zone de notification, rotation arretee (niveaux de gris)

Les .rgba sont du RGBA brut non premultiplie, ligne du haut en premier.

Prerequis : pip install pillow
Usage : py -3 tools/gen_icons.py
"""

from pathlib import Path

from PIL import Image, ImageChops, ImageDraw

ASSETS = Path(__file__).resolve().parent.parent / "assets"
ICO_SIZES = (16, 20, 24, 32, 40, 48, 64, 256)
# Grille de dessin, independante de la taille finale.
GRID = 256
# Facteur de surechantillonnage : c'est lui qui lisse les obliques.
S = 8

LEAD = "#17121F"
BACK = "#5A34AE"
BACK_TOP = "#7D55DB"
BACK_LEFT = "#6840C2"
BACK_RIGHT = "#4A2A9A"
LIGHT_GLASS = "#E2D5FF"
COPPER_GLASS = "#F0643F"


def _margin(size: int) -> int:
    """Marge transparente autour du carreau, en pixels entiers pour un bord net."""
    return size // 16 if size <= 32 else round(size / 32)


def draw_icon(size: int) -> Image.Image:
    """Dessine l'icone a la taille demandee, en RGBA."""
    side = size * S
    scale = side / GRID
    small = size <= 32

    def snap(value: float) -> float:
        """Cale une ordonnee sur un pixel entier de la taille finale."""
        return round(value * size / GRID) * GRID / size

    top, notch, tip = snap(56), 136, snap(212)
    left, right, arm = (36, 220, 60) if small else (34, 222, 62)
    panes = [
        ([(-20, -20), (276, -20), (right, top), (left, top)], BACK_TOP),
        ([(-20, -20), (left, top), (128, tip), (128, 276), (-20, 276)], BACK_LEFT),
        ([(276, -20), (right, top), (128, tip), (128, 276), (276, 276)], BACK_RIGHT),
        ([(left + arm, top), (right - arm, top), (128, notch)], BACK),
        ([(left, top), (left + arm, top), (128, notch), (128, tip)], LIGHT_GLASS),
        ([(right, top), (right - arm, top), (128, notch), (128, tip)], COPPER_GLASS),
    ]

    image = Image.new("RGB", (side, side), BACK)
    pen = ImageDraw.Draw(image)
    outlines = [[(x * scale, y * scale) for x, y in points] for points, _ in panes]
    for outline, (_, color) in zip(outlines, panes):
        pen.polygon(outline, fill=color)
    if not small:
        width = round(7 * scale)
        for outline in outlines:
            pen.line([*outline, outline[0], outline[1]], fill=LEAD, width=width, joint="curve")

    mask = Image.new("L", (side, side), 0)
    m = _margin(size) * S
    ImageDraw.Draw(mask).rounded_rectangle(
        (m, m, side - m - 1, side - m - 1), radius=(side - 2 * m) * 0.2, fill=255
    )
    # Couleurs et transparence reduites a part : aucun lisere sombre au bord.
    icon = image.resize((size, size), Image.BOX).convert("RGBA")
    icon.putalpha(mask.resize((size, size), Image.BOX))
    return icon


def to_gray(icon: Image.Image) -> Image.Image:
    """Meme dessin en niveaux de gris, transparence conservee."""
    gray = icon.convert("L")
    return Image.merge("RGBA", (gray, gray, gray, icon.getchannel("A")))


def write_ico(path: Path) -> None:
    """Ecrit le .ico, puis verifie que chaque taille porte son propre dessin."""
    images = [draw_icon(t) for t in ICO_SIZES]
    images[-1].save(
        path, sizes=[(t, t) for t in ICO_SIZES], append_images=images[:-1]
    )
    for size, expected in zip(ICO_SIZES, images):
        with Image.open(path) as ico:
            ico.size = (size, size)
            actual = ico.convert("RGBA")
        if ImageChops.difference(actual, expected).getbbox(alpha_only=False):
            raise RuntimeError(f"{path.name} : l'entree {size} px n'est pas le dessin attendu")


def main() -> None:
    write_ico(ASSETS / "icon.ico")
    draw_icon(256).save(ASSETS / "icon.png")
    raw_files = {
        "icon-64.rgba": draw_icon(64),
        "stitch/app-64.rgba": draw_icon(64),
        "menu/app-16.rgba": draw_icon(16),
        "tray-active-32.rgba": draw_icon(32),
        "tray-pause-32.rgba": to_gray(draw_icon(32)),
    }
    for name, icon in raw_files.items():
        (ASSETS / name).write_bytes(icon.tobytes())
    print(f"{len(raw_files) + 2} fichiers ecrits dans {ASSETS}")


if __name__ == "__main__":
    main()
