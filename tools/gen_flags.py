"""Genere les drapeaux 24x16 du selecteur de langue au format RGBA brut.

Les drapeaux fr et en ont ete produits a la main hors depot ; ce script produit
les suivants, dont les formes (losange, disque, etoiles) demandent un rendu
anti-aliase que le trace pixel par pixel ne donne pas.

Sortie : assets/stitch/flag-<code>-24.rgba, 24*16*4 = 1536 octets, RGBA non
premultiplie, ligne du haut en premier, entierement opaque. C'est exactement ce
qu'attend egui::ColorImage::from_rgba_unmultiplied([24, 16], ...).

Usage : py -3 tools/gen_flags.py
"""

import math
import os

LARGEUR = 24
HAUTEUR = 16
# Facteur de suraechantillonnage : chaque pixel final est la moyenne de S*S
# echantillons, seul moyen d'obtenir un cercle lisible a cette taille.
S = 8


def _melange(couleurs):
    """Moyenne d'une liste de couleurs RVB."""
    n = len(couleurs)
    return tuple(sum(c[i] for c in couleurs) // n for i in range(3))


def _rendu(f, s=S):
    """Applique f(x, y) -> RVB sur une grille suraechantillonnee, en coordonnees
    normalisees (0..1 sur chaque axe), et renvoie les octets RGBA.

    s = 1 desactive le lissage : sur des motifs d'un ou deux pixels (les petites
    etoiles chinoises), la moyenne delave le jaune en orange et le motif
    disparait ; un trace franc est plus lisible qu'un contour lisse."""
    octets = bytearray()
    for py in range(HAUTEUR):
        for px in range(LARGEUR):
            echantillons = []
            for sy in range(s):
                for sx in range(s):
                    x = (px + (sx + 0.5) / s) / LARGEUR
                    y = (py + (sy + 0.5) / s) / HAUTEUR
                    echantillons.append(f(x, y))
            r, v, b = _melange(echantillons)
            octets += bytes((r, v, b, 255))
    return bytes(octets)


def _dans_etoile(x, y, cx, cy, rayon, rotation=-math.pi / 2):
    """Vrai si (x, y) est dans une etoile a cinq branches centree en (cx, cy).
    Coordonnees en unites d'ecran (rapport d'aspect deja applique)."""
    dx, dy = x - cx, y - cy
    dist = math.hypot(dx, dy)
    if dist > rayon:
        return False
    if dist < 1e-9:
        return True
    angle = math.atan2(dy, dx) - rotation
    # Rayon du contour de l'etoile pour cet angle : interpolation lineaire entre
    # pointe (rayon) et creux (rayon * ratio) sur chaque demi-secteur.
    secteur = math.pi * 2 / 5
    a = angle % secteur
    a = min(a, secteur - a) / (secteur / 2)  # 0 sur la pointe, 1 dans le creux
    ratio_creux = 0.382  # rapport classique d'une etoile a cinq branches
    contour = rayon * (1 - a * (1 - ratio_creux))
    return dist <= contour


def drapeau_pt(x, y):
    """Bresil : fond vert, losange jaune, disque bleu.

    C'est bien le Bresil et non le Portugal : la traduction du code langue
    "pt" est du portugais du Bresil (docs/archive/specs/2026-07-24-traduction-
    portugais.md). Le jour ou une variante portugaise d'Europe sera ajoutee,
    elle prendra son propre code et `drapeau_pt_pt` ci-dessous."""
    vert, jaune, bleu = (0, 151, 57), (254, 221, 0), (1, 33, 105)
    # Losange : les proportions officielles rentrent mal a 24x16, on prend un
    # losange inscrit avec une marge egale sur les deux axes.
    if abs(x - 0.5) / 0.42 + abs(y - 0.5) / 0.42 <= 1:
        # Disque : cercle en unites d'ecran, donc x remis a l'echelle.
        if math.hypot((x - 0.5) * LARGEUR, (y - 0.5) * HAUTEUR) <= 3.4:
            return bleu
        return jaune
    return vert


def drapeau_pt_pt(x, y):
    """Portugal : bande verte sur les deux cinquiemes de gauche, rouge sur le
    reste, sphere armillaire jaune centree sur la jonction.

    Pas encore utilise (absent de la table DRAPEAUX) : ecrit d'avance pour la
    future variante portugais d'Europe, le code "pt" restant au Bresil.

    Le blason est illisible a 24x16 : on n'en garde que ce qui reste
    reconnaissable, l'anneau jaune de la sphere, un disque rouge (la bordure
    de l'ecusson) et une tache blanche au centre."""
    vert, rouge, jaune, blanc = (0, 102, 71), (255, 0, 0), (255, 228, 0), (255, 255, 255)
    # Cercles en unites d'ecran, sinon le rapport d'aspect 24x16 les ovalise.
    ex, ey = x * LARGEUR, y * HAUTEUR
    cx, cy = LARGEUR * 0.4, HAUTEUR / 2
    d = math.hypot(ex - cx, ey - cy)
    if d <= 1.0:
        return blanc
    if d <= 2.3:
        return rouge
    if d <= 3.4:
        return jaune
    return vert if x < 0.4 else rouge


def drapeau_es(x, y):
    """Espagne : bandes rouge / jaune / rouge, la jaune deux fois plus haute.
    Les armoiries sont illisibles a cette taille, elles sont omises."""
    rouge, jaune = (198, 11, 30), (255, 196, 0)
    return jaune if 0.25 <= y < 0.75 else rouge


def drapeau_hi(x, y):
    """Inde : safran / blanc / vert, chakra bleu marine au centre."""
    safran, blanc, vert, marine = (255, 153, 51), (255, 255, 255), (19, 136, 8), (0, 0, 128)
    if y < 1 / 3:
        return safran
    if y >= 2 / 3:
        return vert
    d = math.hypot((x - 0.5) * LARGEUR, (y - 0.5) * HAUTEUR)
    # Anneau : un disque plein serait une tache, un anneau trop fin disparait.
    if 1.0 <= d <= 2.5:
        return marine
    return blanc


def drapeau_zh(x, y):
    """Chine : fond rouge, grande etoile jaune et quatre petites."""
    rouge, jaune = (238, 28, 37), (255, 222, 0)
    ex, ey = x * LARGEUR, y * HAUTEUR
    if _dans_etoile(ex, ey, 4.2, 4.2, 3.0):
        return jaune
    # Les quatre petites etoiles ne font qu'un pixel : centres cales sur le
    # milieu d'un pixel pour donner un carre jaune franc, pas une tache.
    for cx, cy in ((8.5, 1.5), (10.5, 3.5), (10.5, 6.5), (8.5, 8.5)):
        if math.hypot(ex - cx, ey - cy) <= 0.6:
            return jaune
    return rouge


# Code de langue -> (fonction de dessin, suraechantillonnage).
DRAPEAUX = {
    "pt": (drapeau_pt, S),
    "es": (drapeau_es, S),
    "hi": (drapeau_hi, S),
    "zh": (drapeau_zh, 1),
}


def main():
    racine = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    dossier = os.path.join(racine, "assets", "stitch")
    for code, (f, s) in DRAPEAUX.items():
        chemin = os.path.join(dossier, "flag-{}-24.rgba".format(code))
        octets = _rendu(f, s)
        assert len(octets) == LARGEUR * HAUTEUR * 4, len(octets)
        with open(chemin, "wb") as sortie:
            sortie.write(octets)
        print("ecrit {} ({} octets)".format(chemin, len(octets)))


if __name__ == "__main__":
    main()
