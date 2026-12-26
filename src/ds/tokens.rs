use egui::{Color32, FontFamily, FontId, Rounding, TextStyle};

use super::palette::Palette;

/// FontId de la famille d'accent (Public Sans via `install_fonts`), reservee au
/// SEUL titre "Vitral" (`src/ui_central.rs`).
pub fn accent_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("accent".into()))
}

fn eclaircir(c: Color32, delta: u8) -> Color32 {
    Color32::from_rgb(
        c.r().saturating_add(delta),
        c.g().saturating_add(delta),
        c.b().saturating_add(delta),
    )
}

/// Configure le style du theme egui courant (coins, fills palette, padding).
/// A rappeler chaque frame apres `ctx.set_theme(...)` pour suivre Clair /
/// Sombre / Auto et la variante graphite|ardoise.
pub fn apply_style(ctx: &egui::Context, palette: Palette) {
    let rounding = Rounding::same(RADIUS);
    let widget_fill = eclaircir(palette.surface, 14);

    ctx.style_mut(|style| {
        style.visuals.widgets.noninteractive.rounding = rounding;
        style.visuals.widgets.inactive.rounding = rounding;
        style.visuals.widgets.hovered.rounding = rounding;
        style.visuals.widgets.active.rounding = rounding;
        style.visuals.widgets.open.rounding = rounding;
        style.visuals.window_rounding = rounding;
        style.visuals.menu_rounding = rounding;

        style.visuals.panel_fill = palette.bg;
        style.visuals.window_fill = palette.bg;
        style.visuals.faint_bg_color = palette.surface;
        style.visuals.extreme_bg_color = palette.bg;

        style.visuals.widgets.inactive.weak_bg_fill = widget_fill;
        style.visuals.widgets.inactive.bg_fill = widget_fill;
        style.visuals.widgets.inactive.fg_stroke.color = palette.ink;
        style.visuals.widgets.hovered.weak_bg_fill = eclaircir(palette.surface, 28);
        style.visuals.widgets.hovered.fg_stroke.color = palette.ink;
        style.visuals.widgets.active.weak_bg_fill = eclaircir(palette.surface, 40);
        style.visuals.widgets.active.fg_stroke.color = palette.ink;
        style.visuals.widgets.noninteractive.fg_stroke.color = palette.ink;
        style.visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, palette.hairline);
        style.visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, palette.hairline);

        // Texte choisi d'une liste : en clair, le bleu d'egui sur brique est
        // illisible ; meme choix que les puces (brique sur oxide pale).
        if palette.est_clair() || palette.accent_libre {
            style.visuals.selection.bg_fill = palette.oxide_dim;
            style.visuals.selection.stroke.color = palette.oxide_label();
        } else {
            style.visuals.selection.bg_fill = palette.oxide;
        }
        style.visuals.hyperlink_color = palette.oxide;

        style.spacing.button_padding = egui::vec2(12.0, 6.0);
        style.spacing.tooltip_width = INFOBULLE_W;
        style
            .text_styles
            .insert(TextStyle::Heading, FontId::proportional(FONT_TITLE));
        style
            .text_styles
            .insert(TextStyle::Body, FontId::proportional(FONT_BODY));
        style
            .text_styles
            .insert(TextStyle::Button, FontId::proportional(FONT_BUTTON));
        style
            .text_styles
            .insert(TextStyle::Small, FontId::proportional(TEXT_SMALL));
    });
    ctx.data_mut(|d| d.insert_temp(egui::Id::new(super::palette::PALETTE_MEM_ID), palette));
}

// Semantic color palette
pub const COLOR_ERROR: Color32 = Color32::from_rgb(220, 38, 38);

/// Jeton semantique "avertissement / vide" (docs/DESIGN.md, section Color) :
/// #EAB308, ambre - distinct de `PRIMARY`/`CTA` (oxide #D8624A) pour que la
/// regle des deux couleurs reste vraie (l'oxide n'est jamais utilise hors
/// Demarrer/Arreter). Introduit en Phase 5 (zone centrale, seule
/// consommatrice de COLOR_WARNING/COLOR_EMPTY a l'epoque de cette conversion).
pub const AMBER: Color32 = Color32::from_rgb(234, 179, 8);
pub const COLOR_WARNING: Color32 = AMBER;
pub const COLOR_EMPTY: Color32 = AMBER;

/// Couleur primaire : oxide graphite #D8624A (Demarrer, Arreter).
pub const PRIMARY: Color32 = Color32::from_rgb(216, 98, 74);

// Etats d'interaction du bouton primaire. Le bouton Demarrer/Arreter est
// peint a la main et ne passe pas par style.interact() : sans ces trois
// nuances il gardait PRIMARY en toute circonstance, donc aucun survol et
// aucun etat enfonce. L'utilisateur ne percevait pas que son clic avait
// porte et cliquait de nouveau, ce qui rebasculait l'etat.
/// Survol du bouton primaire : oxide eclairci (#E8705A).
pub const PRIMARY_HOVER: Color32 = Color32::from_rgb(232, 112, 90);
/// Bouton primaire enfonce : oxide assombri (#C4553C).
pub const PRIMARY_ACTIVE: Color32 = Color32::from_rgb(196, 85, 60);
/// Bouton primaire inerte (action lourde en cours) : oxide eteint (#B0432B).
pub const PRIMARY_INERTE: Color32 = Color32::from_rgb(176, 67, 43);
/// Texte du bouton primaire inerte : blanc attenue.
pub const TEXT_SUR_PRIMARY_INERTE: Color32 = Color32::from_rgb(216, 216, 216);

// Accent : violet historique #AE72F8. Plus consomme par l'UI (oxide unique).
#[allow(dead_code)]
pub const ACCENT: Color32 = Color32::from_rgb(174, 114, 248);

/// Glyphe etoile deja favorite : or #FDC500. Distinct de `AMBER` (#EAB308,
/// avertissement / vide) : meme famille chaude, role different.
pub const FAVORI: Color32 = Color32::from_rgb(253, 197, 0);

/// Badge VID et filtre VIDÉOS : sable chaud.
pub const MEDIA_VID: Color32 = Color32::from_rgb(214, 154, 122);
/// Badge IMG et filtre IMAGES : cyan de console.
pub const MEDIA_IMG: Color32 = Color32::from_rgb(122, 168, 186);
/// Ancien chrome neutre des seeks (P2-3). Plus consomme par `encre_seek`
/// depuis la restauration des teintes directionnelles ; garde pour les tests
/// de non-collision et comme reference historique.
#[allow(dead_code)]
pub const SEEK_INK: Color32 = Color32::from_rgb(196, 200, 206);
/// Alias historique de `MEDIA_IMG` (badges / filtres IMG).
#[allow(dead_code)]
pub const SEEK_REWIND: Color32 = MEDIA_IMG;
/// Alias historique de `MEDIA_VID` (badges / filtres VID).
#[allow(dead_code)]
pub const SEEK_FORWARD: Color32 = MEDIA_VID;

/// Seeks recul (-10 / -1) allumés : bleu pastel. Distinct de `MEDIA_IMG`
/// (cyan reserve aux badges/filtres depuis P2-3) : dominante bleue (b > g)
/// plus marquee que `MEDIA_IMG` (b et g proches).
pub const SEEK_BACK_INK: Color32 = Color32::from_rgb(150, 190, 224);
/// Seeks avance (+1 / +10) allumés : rouge/rose pastel. Distinct de
/// `MEDIA_VID` (sable chaud, b < g < r) et de la famille oxyde de
/// Bannir/Corbeille (`regie.rs`, meme ordre b < g < r) : ici b > g, teinte
/// froide (magenta) plutot que chaude (orange). Jamais `COLOR_ERROR` plein.
pub const SEEK_FWD_INK: Color32 = Color32::from_rgb(230, 140, 168);

// Fond des boutons neutres et des cartes (#2E2E2E, theme sombre).
// Plus consomme par l'UI : `apply_style` lit `Palette.surface`. Garde pour
// les tests d'invariants et la doc des jetons.
#[allow(dead_code)]
pub const SURFACE: Color32 = Color32::from_rgb(46, 46, 46);

// Fond de fenetre quasi noir (#0A0A0A, theme sombre).
#[allow(dead_code)]
pub const BG: Color32 = Color32::from_rgb(10, 10, 10);

// --- Socle de jetons nommes par role (docs/PRD.md, decision "Palette et
// jetons" ; docs/PLAN.md, Phase 2) ---
//
// Quatre roles nommes par fonction, jamais par teinte : bg, surface, accent,
// cta. `BG`, `SURFACE` et `ACCENT` ci-dessus portent deja ces noms de role ;
// les alias suivants completent le socle sans dupliquer les valeurs :
// - le role "surface" couvre deux paliers (#1C1C1C et #2E2E2E) ;
// - le role "cta" est l'action Demarrer/Arreter, jusqu'ici nommee PRIMARY
//   (nom conserve pour les ecrans, qui l'utilisent encore tel quel).
// Ces jetons portent les memes valeurs que PRIMARY/SURFACE ci-dessus : cette
// tranche n'introduit aucun changement de couleur visible, seuls les ecrans
// passeront de PRIMARY/SURFACE a CTA/SURFACE_2 un par un (Phases 3 a 7).

/// Jeton "surface", premier palier (#1C1C1C). Pas encore consomme par un
/// ecran : reserve pour les tranches suivantes (docs/PLAN.md, Phases 3 a 7).
#[allow(dead_code)]
pub const SURFACE_1: Color32 = Color32::from_rgb(28, 28, 28);

/// Jeton "surface", second palier (#2E2E2E). Alias de role pour `SURFACE`.
#[allow(dead_code)]
pub const SURFACE_2: Color32 = SURFACE;

/// Jeton "cta" : action Demarrer/Arreter, oxide #D8624A. Alias de role pour
/// `PRIMARY`, seul emploi autorise pour ce jeton (docs/PRD.md, "Regle
/// d'emploi des deux couleurs"). Pas encore consomme par un ecran : PRIMARY
/// reste la source utilisee jusqu'a sa propre tranche de conversion.
#[allow(dead_code)]
pub const CTA: Color32 = PRIMARY;

// Echelle typographique a trois valeurs, cible du chantier (docs/PRD.md,
// decision "Typographie") : corps et boutons a la meme taille, titres au-
// dessus. Consommee par `apply_style` ; les echelles intermediaires
// (TEXT_BTN_FULL, TEXT_BTN_XL, TEXT_LABEL_LG, TEXT_LABEL_XL) restent en place
// pour les ecrans jusqu'a leur propre tranche de destylisation.
pub const FONT_BODY: f32 = 14.0;
pub const FONT_BUTTON: f32 = 14.0;
pub const FONT_TITLE: f32 = 18.0;

// --- Echelle de la maquette Claude Design (Vitral Console.dc.html) ---
//
// La maquette compose en 9 -> 15 px sur deux familles : JetBrains Mono pour
// les libelles de regie et tous les chiffres, Public Sans pour le texte
// courant. Segoe UI rendant plus petit a taille egale, chaque valeur est
// remontee d'environ 1 px pour conserver la MESURE optique de la maquette
// plutot que sa valeur nominale. Ces quatre jetons ne remplacent pas
// l'echelle a trois valeurs ci-dessus (corps / boutons / titres) : ils
// portent la densite de la console de regie, ou la maquette descend sous le
// corps sur les libelles capitales et les chiffres.
/// Libelles mono capitales (9 / 9.5 px maquette) : EN LECTURE, PROFIL,
/// INTERVALLE, badges VID/IMG, en-tetes de la table session.
pub const FONT_MONO_MICRO: f32 = 10.5;
/// Chiffres et libelles mono secondaires (10.5 / 11 px maquette) : compteurs
/// de la bande statut, heure et compte de vues de la table, pas de seek.
pub const FONT_MONO_SMALL: f32 = 11.5;
/// Chronometre des puits M1/M2 (15 px maquette), mono tabulaire.
pub const FONT_CHRONO: f32 = 15.0;
/// Texte courant dense (11.5 / 12 px maquette) : nom de fichier d'une ligne
/// de table, libelle des boutons d'action, libelle de profil.
pub const FONT_UI_SMALL: f32 = 12.5;
// Libelles des GRANDS boutons de regie (CTA Demarrer/Arreter, bouton NOIR,
// Reinitialiser le cycle, Quitter du pied etendu). Ces boutons ont une boite
// imposee et bien plus haute que leur libelle : le texte y flottait a la
// taille des libelles denses. Regle retenue : taille = 0,50 x hauteur de
// boite, ce qui laisse la moitie de la boite en air et reste sous le plafond
// impose par `BTN_H_MD` et le `button_padding` (voir les tests plus bas).
// Ces deux tokens ne servent QUE a ces quatre libelles : ils ne remplacent
// ni FONT_BUTTON (echelle globale des boutons egui), ni FONT_UI_SMALL, ni
// FONT_MONO_MICRO, tous inchanges.
/// Libelle des grands boutons en boite `TRANSPORT_H` (CTA, NOIR).
pub const FONT_REGIE_CTA: f32 = 17.0;
/// Libelle des grands boutons en boite `BTN_H_MD` (pied etendu).
pub const FONT_REGIE_ACTION: f32 = 16.0;

// --- Geometrie de la maquette ---
/// Hauteur de la bande transport : carres et CTA (maquette : 34 px).
pub const TRANSPORT_H: f32 = 34.0;
/// Largeur des carres de transport (maquette : 44 px).
pub const TRANSPORT_CARRE_W: f32 = 44.0;
/// Pastilles Favori / Bannir des puits d'ecran (maquette : 28 x 24).
pub const CHIP_W: f32 = 28.0;
/// Hauteur des pastilles Favori / Bannir (maquette : 24 px).
pub const CHIP_H: f32 = 24.0;
/// Cases de seek +-10 (maquette : 34 px, trois caracteres).
pub const SEEK_W_LARGE: f32 = 34.0;
/// Cases de seek +-1 (maquette : 30 px, deux caracteres).
pub const SEEK_W_PETIT: f32 = 30.0;
/// Hauteur des cases de seek (maquette : 20 px).
pub const SEEK_H: f32 = 20.0;
/// Hauteur des boutons d'action d'une ligne de table (maquette : 22 px).
pub const ACTION_BTN_H: f32 = 22.0;
/// Ecart entre deux boutons d'action d'une meme ligne (maquette : gap 4).
pub const ACTION_BTN_GAP: f32 = 4.0;
/// Hauteur d'une puce de piste segmentee (maquette : option de 20 px, portee
/// a 24 pour Segoe UI). Valeur IMPOSEE, jamais `interact_size.y` : deux pistes
/// voisines doivent avoir exactement la meme hauteur, quel que soit le
/// contenu de leurs puces.
pub const PILL_H: f32 = 24.0;
/// Marge interne du cadre d'une piste segmentee (maquette : padding 2 px).
pub const PISTE_MARGE: f32 = 2.0;
/// Hauteur hors-tout d'une piste segmentee : la puce plus les deux marges du
/// cadre. Le filet du cadre est peint SUR le rectangle et ne l'agrandit pas.
/// Sert aussi de hauteur aux boutons poses sur la meme rangee, pour que la
/// bande THEME s'aligne au pixel.
pub const PISTE_H: f32 = PILL_H + 2.0 * PISTE_MARGE;
/// Hauteur de l'en-tete de la table session (maquette : 6px + 9px + 6px).
pub const TABLE_ENTETE_H: f32 = 22.0;
/// Tracking des libelles mono capitales (~0.12 em a FONT_MONO_MICRO).
pub const MONO_TRACKING: f32 = 1.26;

// Echelle typographique (maquette : gros titres, corps lisible). Le style
// global n'utilise plus TEXT_HEADING (voir FONT_TITLE ci-dessus) ; reserve
// pour les ecrans le temps de leur propre tranche de destylisation.
#[allow(dead_code)]
pub const TEXT_HEADING: f32 = 32.0;
// Plus consomme depuis le 2026-08-20 (lot D de la reprise design, critere de
// succes 7) : `stat_chip` etait son dernier appelant et est passe a FONT_BODY.
// Reserve comme ses voisins ; le PRD exclut la chasse au code mort.
#[allow(dead_code)]
pub const TEXT_BODY: f32 = 18.0;
// Alias de role de FONT_BODY depuis le 2026-08-21 (lot 7B de la reprise design,
// critere de succes 7) : l'echelle typographique n'a plus de quatrieme valeur
// sous le corps. `TextStyle::Small` reste enregistre via ce jeton, si bien que
// tout appelant de `.small()` rend desormais au corps.
pub const TEXT_SMALL: f32 = FONT_BODY;
// Texte des boutons pleine largeur (Parametres, Quitter, Retour, Vue
// etendue) : plus grand que le corps pour la lisibilite.
// Plus consomme depuis le 2026-08-20 (lot B de la reprise design, critere de
// succes 7) : `button_danger_sized` etait son dernier appelant et est passe a
// FONT_BUTTON. Reserve comme ses voisins ; le PRD exclut la chasse au code mort.
#[allow(dead_code)]
pub const TEXT_BTN_FULL: f32 = 22.0;
// Texte du bouton principal Demarrer/Arreter : encore plus grand que les
// autres boutons pleine largeur (action centrale de l'app).
// Plus consomme par button_primary_full (Phase 6, passe a FONT_BUTTON) ;
// reserve jusqu'a suppression definitive si aucun autre ecran n'y revient.
#[allow(dead_code)]
pub const TEXT_BTN_XL: f32 = 26.0;
// Libelles forts des cartes compactes (Ecran N, Theme), plus grands que le corps.
// Plus consomme par le label "Ecran N" du bas de fenetre (Phase 4, passe a
// FONT_TITLE) ; reserve aux autres ecrans jusqu'a leur propre tranche de
// destylisation.
#[allow(dead_code)]
pub const TEXT_LABEL_LG: f32 = 20.0;
// Libelle "Theme" seul sur sa ligne : encore plus grand pour meubler l'espace.
// Plus consomme par le style global ni par la carte Theme (Phase 3, passee a
// FONT_TITLE) ; reserve aux autres ecrans jusqu'a leur propre tranche de
// destylisation.
#[allow(dead_code)]
pub const TEXT_LABEL_XL: f32 = 24.0;
// Colonne de libelle a gauche des lignes "Ecran N" et "Theme" : largeur fixe
// (dessin direct, jamais elargie par le texte) pour que tous les libelles
// partagent le meme bord gauche. La duree, elle, est ancree a DROITE contre
// les boutons +1/+10 (voir ui.rs) : aucun budget de largeur a gerer entre les deux.
pub const LABEL_SLOT_W: f32 = 96.0;
// Texte des colonnes de la carte de statut (ecrans, dossiers, demarrage),
// entre Small et Body pour rester lisible sans deborder des colonnes.
// Plus consomme depuis le 2026-08-20 (lot C de la reprise design, critere de
// succes 7) : le champ Intervalle et son suffixe "s" etaient ses derniers
// appelants et sont passes a FONT_BODY. Reserve comme ses voisins ; le PRD
// exclut la chasse au code mort.
#[allow(dead_code)]
pub const STAT_TEXT_SIZE: f32 = 16.0;
// Glyphe Power de la ligne Parametres / intervalle / demarrage :
// assez petit pour tenir dans un bouton BTN_H_MD.
// Plus consomme depuis la Phase 8 (quota d'icones, badge Demarrage passe en
// texte seul, voir ui_bas.rs) ; reserve au cas ou un ecran y reviendrait.
#[allow(dead_code)]
pub const STAT_POWER_COMPACT_SIZE: f32 = 22.0;

// Window sizing
pub const WINDOW_MIN_W: f32 = 760.0;
// Largeur de la fenetre en mode compact (maquette plus etroite que le mode etendu).
pub const COMPACT_W: f32 = 480.0;
/// Largeur de retour a la ligne des infobulles. Les 500 px par defaut d'egui
/// depassaient la fenetre compacte Legacy : la fin des lignes etait rognee. Les
/// 24 px retires couvrent le cadre de l'infobulle et son filet.
pub const INFOBULLE_W: f32 = COMPACT_W - 24.0;
// Plafond de largeur de la fenetre quand la revue (historique en
// cours/precedentes) est ouverte : la largeur reelle s'ajuste a la ligne la
// plus longue (App::review_needed_w) sans depasser ce plafond ni la zone de
// travail, pour rester lisible sans espace vide superflu.
pub const REVIEW_W: f32 = 760.0;
// Respiration ajoutee a droite du texte dans la largeur ajustee de la revue.
pub const REVIEW_SLACK_W: f32 = 8.0;
pub const WINDOW_MIN_H: f32 = 180.0;
// Largeur minimale contextuelle de la page Parametres (contenu dense : carte
// Profils, lignes Raccourcis) - s'applique par-dessus COMPACT_W/WINDOW_MIN_W
// quand cette vue est ouverte, sans modifier ces deux constantes (voir
// `largeur_fenetre_console` / `fenetre_en_gabarit_etendu`).
pub const PARAMS_MIN_W: f32 = 760.0;
pub const TRAY_MARGIN: f32 = 8.0;

/// Largeur de base de la fenetre console (avant plafond revue / zone de travail).
/// Parametres = `PARAMS_MIN_W` quel que soit le mode compact, pour aligner
/// l'ecran Parametres ouvert depuis le compact sur l'etendu.
pub fn largeur_fenetre_console(compact: bool, parametres: bool) -> f32 {
    if parametres {
        PARAMS_MIN_W
    } else if compact {
        COMPACT_W
    } else {
        WINDOW_MIN_W
    }
}

/// Hauteur "zone de travail" (etendu) vs hauteur au contenu (compact).
/// Les Parametres occupent toujours le gabarit etendu, y compris ouverts
/// depuis la vue compacte.
pub fn fenetre_en_gabarit_etendu(compact: bool, parametres: bool) -> bool {
    !compact || parametres
}

// Vertical spacing
pub const SPACING_XS: f32 = 4.0;
/// Ecart titre → cadre (maquette paramètres : column gap 7 px).
pub const BANDE_TITRE_GAP: f32 = 7.0;
/// Ecart entre deux sections (maquette : gap 14 px). Table étendue : sous l'en-tête.
pub const BANDE_SECTION_GAP: f32 = 14.0;
/// Hauteur d'une ligne de la table session (vue étendue 760). Maquette :
/// padding vertical 7 px de part et d'autre d'un bouton d'action de 22 px,
/// soit 36 px (corps de table 322 px pour 9 lignes).
pub const TABLE_LIGNE_H: f32 = 36.0;
/// Marge interne des colonnes de la table session (mesure galley + pad).
pub const TABLE_COL_PAD: f32 = 10.0;
/// Titres de bande (maquette 9.5 px JetBrains ; 12 px Segoe pour rester lisible).
pub const BANDE_TITRE_SIZE: f32 = 12.0;
/// Tracking des titres de bande (~0.12 em à 12 px).
pub const BANDE_TITRE_TRACKING: f32 = 1.44;
// Reserve pour les espacement intermediaires (non utilise dans le binaire pour l'instant).
#[allow(dead_code)]
pub const SPACING_SM: f32 = 6.0;
// Reserve pour les futurs espacement de sections (non utilise dans le binaire pour l'instant).
#[allow(dead_code)]
pub const SPACING_MD: f32 = 12.0;

// Rayon de coins unifie (Windows 11) : rayon UNIQUE de l'interface, critere de
// succes 9 du PRD. Un second rayon, elargi a 12, coexistait avec celui-ci pour
// les cartes et les gros boutons ; il a ete supprime le 2026-08-20 (lot A de la
// reprise design) apres conversion de ses huit consommateurs. Ne pas en
// reintroduire un second : la suppression de la constante EST la garde.
pub const RADIUS: f32 = 2.0;

// Hauteur minimale des gros boutons pleine largeur (Demarrer/Arreter, dossiers).
pub const BTN_H_LG: f32 = 38.0;

// Hauteur minimale des boutons de navigation a demi-largeur (Fond suivant, etc.).
pub const BTN_H_MD: f32 = 32.0;

/// Hauteur du pied console (intervalle, bascule, engrenage).
pub const PIED_H: f32 = 26.0;
/// Boutons carres du pied (±, icones bascule / engrenage).
pub const PIED_BTN: f32 = 26.0;
/// Carres ± du pied (plus petits que PIED_BTN pour la mediane).
pub const PIED_PLUSMOINS_S: f32 = 20.0;
/// Ecart horizontal entre boutons du pied.
pub const PIED_GAP: f32 = 4.0;

// Scroll area heights
pub const SCROLL_REVIEW_H: f32 = 112.0;
pub const SCROLL_BAN_H: f32 = 91.0;

// Widget dimensions
pub const FILTER_INPUT_W: f32 = 130.0;

// Marges de frame des deux panels (CentralPanel + BottomPanel) en mode compact.
// Valeur empirique couvrant les paddings internes et le separateur entre panels.
pub const COMPACT_PADDING_H: f32 = 24.0;

#[cfg(test)]
// Les tests d'invariants assertent volontairement sur des constantes.
#[allow(clippy::assertions_on_constants)]
mod tests {
    use super::*;

    #[test]
    fn warning_color_is_amber() {
        // Ambre #EAB308 : rouge et vert forts et proches, bleu tres faible
        // (distinct de l'orange CTA, ou le vert reste net en retrait du rouge).
        assert_eq!(COLOR_WARNING, AMBER);
        assert_eq!(COLOR_WARNING, Color32::from_rgb(234, 179, 8));
        assert!(COLOR_WARNING.r() > COLOR_WARNING.g());
        assert!(COLOR_WARNING.g() > COLOR_WARNING.b());
    }

    #[test]
    fn empty_color_equals_warning() {
        assert_eq!(COLOR_EMPTY, COLOR_WARNING);
        assert_eq!(COLOR_EMPTY, AMBER);
    }

    #[test]
    fn amber_differs_from_primary_cta() {
        // La regle des deux couleurs : l'ambre semantique n'est jamais
        // confondu avec l'oxide reserve a Demarrer/Arreter.
        assert_ne!(AMBER, PRIMARY);
    }

    #[test]
    fn error_color_exact() {
        assert_eq!(COLOR_ERROR.r(), 220);
        assert_eq!(COLOR_ERROR.g(), 38);
        assert_eq!(COLOR_ERROR.b(), 38);
    }

    #[test]
    fn accent_is_violet() {
        // Violet maquette #AE72F8 : dominante froide (b > g) et composante rouge elevee (r > g).
        assert_eq!(ACCENT, Color32::from_rgb(174, 114, 248));
        assert!(ACCENT.b() > ACCENT.g());
        assert!(ACCENT.r() > ACCENT.g());
    }

    #[test]
    fn favori_est_or() {
        // Or #FDC500 : rouge et vert forts, bleu nul. Distinct de l'ambre
        // d'avertissement et de l'oxide de marque.
        assert_eq!(FAVORI, Color32::from_rgb(253, 197, 0));
        assert_eq!(FAVORI.r(), 253);
        assert_eq!(FAVORI.g(), 197);
        assert_eq!(FAVORI.b(), 0);
        assert_ne!(FAVORI, AMBER);
        assert_ne!(FAVORI, PRIMARY);
        assert_ne!(MEDIA_IMG, PRIMARY);
        assert_ne!(MEDIA_VID, PRIMARY);
        assert_ne!(MEDIA_IMG, MEDIA_VID);
        assert_ne!(SEEK_INK, PRIMARY);
        assert_ne!(SEEK_INK, MEDIA_VID);
        assert_ne!(SEEK_INK, MEDIA_IMG);
    }

    #[test]
    fn seek_ink_est_chrome_neutre() {
        assert_eq!(SEEK_INK, Color32::from_rgb(196, 200, 206));
        assert_eq!(SEEK_REWIND, MEDIA_IMG);
        assert_eq!(SEEK_FORWARD, MEDIA_VID);
    }

    #[test]
    fn seek_back_fwd_ink_distincts_et_pastel() {
        assert_eq!(SEEK_BACK_INK, Color32::from_rgb(150, 190, 224));
        assert_eq!(SEEK_FWD_INK, Color32::from_rgb(230, 140, 168));
        assert_ne!(SEEK_BACK_INK, SEEK_FWD_INK);
        assert_ne!(SEEK_BACK_INK, SEEK_INK);
        assert_ne!(SEEK_FWD_INK, SEEK_INK);
        assert_ne!(SEEK_BACK_INK, MEDIA_IMG);
        assert_ne!(SEEK_BACK_INK, MEDIA_VID);
        assert_ne!(SEEK_FWD_INK, MEDIA_IMG);
        assert_ne!(SEEK_FWD_INK, MEDIA_VID);
        assert_ne!(SEEK_FWD_INK, COLOR_ERROR);
        assert_ne!(SEEK_BACK_INK, COLOR_ERROR);
        // Jamais l'aplat plein d'erreur : le rouge/rose seek reste un pastel,
        // moins sature que COLOR_ERROR.
        let chroma = |c: Color32| {
            let mx = u16::from(c.r().max(c.g()).max(c.b()));
            let mn = u16::from(c.r().min(c.g()).min(c.b()));
            mx - mn
        };
        assert!(chroma(COLOR_ERROR) > chroma(SEEK_FWD_INK));
        // Bleu pastel : dominante bleue, pas cyan (MEDIA_IMG a g et b proches).
        assert!(SEEK_BACK_INK.b() > SEEK_BACK_INK.g());
        // Rouge/rose pastel : b > g, a l'oppose de la famille oxyde chaude
        // (Bannir/Corbeille/PRIMARY, ou b < g < r).
        assert!(SEEK_FWD_INK.b() > SEEK_FWD_INK.g());
        assert!(SEEK_FWD_INK.r() > SEEK_FWD_INK.b());
    }

    #[test]
    fn primary_is_oxide() {
        // Oxide graphite #D8624A : plus d'orange PowerToys. Hover plus clair,
        // active plus sombre, meme famille (maquette : #E8705A / #C4553C).
        assert_eq!(PRIMARY, Color32::from_rgb(216, 98, 74));
        assert_eq!(PRIMARY_HOVER, Color32::from_rgb(232, 112, 90));
        assert_eq!(PRIMARY_ACTIVE, Color32::from_rgb(196, 85, 60));
        assert!(PRIMARY.r() > PRIMARY.g());
        assert!(PRIMARY.g() > PRIMARY.b());
        assert!(PRIMARY_HOVER.r() > PRIMARY.r());
        assert!(PRIMARY_ACTIVE.r() < PRIMARY.r());
    }

    #[test]
    fn primary_differs_from_warning() {
        assert_ne!(PRIMARY, COLOR_WARNING);
    }

    #[test]
    fn window_min_size_positive() {
        assert!(WINDOW_MIN_W > 0.0);
        assert!(WINDOW_MIN_H > 0.0);
        assert!(TRAY_MARGIN > 0.0);
    }

    #[test]
    fn largeurs_fenetre_console_regie() {
        // compact sans parametres
        assert_eq!(COMPACT_W, 480.0);
        assert_eq!(largeur_fenetre_console(true, false), COMPACT_W);
        // compact + parametres : plancher PARAMS, jamais retrecir
        assert_eq!(COMPACT_W.max(PARAMS_MIN_W), 760.0);
        assert_eq!(largeur_fenetre_console(true, true), PARAMS_MIN_W);
        // etendu
        assert_eq!(WINDOW_MIN_W, 760.0);
        assert_eq!(largeur_fenetre_console(false, false), WINDOW_MIN_W);
        // etendu + parametres : meme largeur
        assert_eq!(WINDOW_MIN_W.max(PARAMS_MIN_W), 760.0);
        assert_eq!(largeur_fenetre_console(false, true), PARAMS_MIN_W);
        // revue : plafond aligne sur l'etendu
        assert_eq!(REVIEW_W, 760.0);
        assert!(REVIEW_W >= WINDOW_MIN_W);
        assert!(PARAMS_MIN_W >= WINDOW_MIN_W);
    }

    #[test]
    fn parametres_utilisent_le_gabarit_etendu_meme_depuis_compact() {
        assert!(
            !fenetre_en_gabarit_etendu(true, false),
            "compact hors parametres : hauteur au contenu"
        );
        assert!(
            fenetre_en_gabarit_etendu(true, true),
            "parametres depuis compact : meme hauteur que l'etendu"
        );
        assert!(fenetre_en_gabarit_etendu(false, false));
        assert!(fenetre_en_gabarit_etendu(false, true));
    }

    #[test]
    fn spacing_ordered() {
        assert!(SPACING_XS < SPACING_SM);
        assert!(SPACING_SM < SPACING_MD);
        assert_eq!(BANDE_TITRE_GAP, 7.0);
        assert_eq!(BANDE_SECTION_GAP, 14.0);
        assert!(BANDE_TITRE_GAP < BANDE_SECTION_GAP);
        assert_eq!(BANDE_TITRE_SIZE, 12.0);
        assert!(BANDE_TITRE_SIZE < FONT_BODY);
        assert_eq!(TABLE_LIGNE_H, 36.0);
        assert_eq!(TABLE_LIGNE_H, 2.0 * 7.0 + ACTION_BTN_H);
        assert_eq!(TABLE_COL_PAD, 10.0);
        assert!(TABLE_LIGNE_H > FONT_BODY);
    }

    #[test]
    fn scroll_heights_positive() {
        assert!(SCROLL_REVIEW_H > 0.0);
        assert!(SCROLL_BAN_H > 0.0);
    }

    #[test]
    fn texte_boutons_pleine_largeur_ordonne() {
        // Le texte des boutons pleine largeur est entre le corps et le titre ;
        // Demarrer/Arreter (XL) domine les autres boutons pleine largeur.
        assert!(TEXT_BODY < TEXT_BTN_FULL);
        assert!(TEXT_BTN_FULL < TEXT_BTN_XL);
        assert!(TEXT_BTN_XL < TEXT_HEADING);
    }

    #[test]
    fn btn_heights_ordered() {
        // Les boutons MD sont plus petits que les LG.
        assert!(BTN_H_MD < BTN_H_LG);
        // Rayon UNIQUE de l'interface (critere de succes 9 du PRD) : l'ancien
        // invariant comparait RADIUS au second rayon, elargi a 12, supprime le
        // 2026-08-20. Il est remplace par la valeur exacte du rayon restant.
        assert_eq!(RADIUS, 2.0);
    }

    #[test]
    fn bg_est_le_fond_quasi_noir_du_prd() {
        // #0A0A0A
        assert_eq!(BG, Color32::from_rgb(10, 10, 10));
    }

    #[test]
    fn surface_1_et_surface_2_portent_les_deux_paliers_du_prd() {
        // #1C1C1C puis #2E2E2E (docs/PRD.md, decision "Palette et jetons").
        assert_eq!(SURFACE_1, Color32::from_rgb(28, 28, 28));
        assert_eq!(SURFACE_2, Color32::from_rgb(46, 46, 46));
        assert_eq!(SURFACE_2, SURFACE);
        assert_ne!(SURFACE_1, SURFACE_2);
    }

    #[test]
    fn cta_est_l_alias_de_role_de_primary() {
        assert_eq!(CTA, PRIMARY);
        assert_eq!(CTA, Color32::from_rgb(216, 98, 74));
    }

    #[test]
    fn apply_style_pose_la_palette_sur_le_theme_courant() {
        let ctx = egui::Context::default();
        let pal = crate::ds::palette::Palette::graphite();
        apply_style(&ctx, pal);
        let style = ctx.style();
        assert_eq!(style.visuals.panel_fill, pal.bg);
        assert_eq!(style.visuals.window_fill, pal.bg);
        assert_eq!(style.visuals.faint_bg_color, pal.surface);
        assert_eq!(style.visuals.selection.bg_fill, pal.oxide);
        assert_eq!(style.visuals.hyperlink_color, pal.oxide);
        assert_eq!(
            style.visuals.widgets.noninteractive.bg_stroke.color,
            pal.hairline
        );
        assert_ne!(style.visuals.selection.bg_fill, ACCENT);
        assert_eq!(style.visuals.widgets.inactive.fg_stroke.color, pal.ink);
        assert_eq!(style.visuals.window_rounding, Rounding::same(RADIUS));
        assert_eq!(
            style.visuals.widgets.inactive.rounding,
            Rounding::same(RADIUS)
        );
    }

    #[test]
    fn apply_style_papier_selection_oxide_pas_violet() {
        let ctx = egui::Context::default();
        let pal = crate::ds::palette::Palette::papier();
        apply_style(&ctx, pal);
        let style = ctx.style();
        let selection = style.visuals.selection;
        assert_eq!(selection.bg_fill, pal.oxide_dim);
        assert!(crate::ds::contraste(selection.stroke.color, selection.bg_fill) >= 4.5);
        assert_eq!(style.visuals.hyperlink_color, pal.oxide);
        assert_ne!(selection.bg_fill, ACCENT);
        assert_eq!(style.visuals.panel_fill, pal.bg);
    }

    #[test]
    fn une_longue_infobulle_tient_dans_la_fenetre_compacte() {
        let ctx = egui::Context::default();
        apply_style(&ctx, crate::ds::palette::Palette::graphite());
        let ecran = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(COMPACT_W, 600.0));
        let texte = "Profil au nom beaucoup trop long pour la bande ".repeat(4);
        let mut contenu = egui::Rect::NOTHING;
        // Deux passes : egui ne connait la taille de l'infobulle qu'a la seconde.
        for _ in 0..2 {
            let entree = egui::RawInput {
                screen_rect: Some(ecran),
                ..Default::default()
            };
            let _ = ctx.run(entree, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    ui.label("Profil").show_tooltip_ui(|ui| {
                        // Meme borne que `on_hover_text`.
                        ui.set_max_width(ui.spacing().tooltip_width);
                        contenu = ui.label(&texte).rect;
                    });
                });
            });
        }
        let cadre = contenu.expand2(ctx.style().spacing.menu_margin.sum() / 2.0);
        assert!(cadre.left() >= ecran.left(), "cadre {cadre:?}");
        assert!(cadre.right() <= ecran.right(), "cadre {cadre:?}");
    }

    #[test]
    fn echelle_typographique_a_trois_valeurs_corps_boutons_titres() {
        // Corps et boutons partagent la meme taille ; les titres dominent.
        assert_eq!(FONT_BODY, 14.0);
        assert_eq!(FONT_BUTTON, 14.0);
        assert_eq!(FONT_TITLE, 18.0);
        assert_eq!(FONT_BODY, FONT_BUTTON);
        assert!(FONT_BODY < FONT_TITLE);
    }

    #[test]
    fn text_small_est_l_alias_de_role_de_font_body() {
        // L'echelle n'a pas de quatrieme valeur sous le corps : TEXT_SMALL reste
        // l'alias de role de FONT_BODY sur lequel `TextStyle::Small` est
        // enregistre. Cet alias sert notamment au chemin faible rendu par
        // `label_elide_px_weak`. Les boutons `Button::small()` d'egui
        // forcent explicitement `TextStyle::Body` et n'utilisent donc pas
        // `TextStyle::Small`.
        assert_eq!(TEXT_SMALL, FONT_BODY);
    }

    #[test]
    fn echelle_maquette_sous_le_corps_et_ordonnee() {
        // La regie descend sous le corps : les libelles capitales mono sont
        // les plus petits, puis les chiffres secondaires, puis le texte dense.
        assert!(FONT_MONO_MICRO < FONT_MONO_SMALL);
        assert!(FONT_MONO_SMALL < FONT_UI_SMALL);
        assert!(FONT_UI_SMALL < FONT_BODY);
        // Le chronometre domine le corps (15 px maquette).
        assert!(FONT_CHRONO > FONT_BODY);
        assert!(FONT_CHRONO < FONT_TITLE);
    }

    #[test]
    fn echelle_regie_grands_boutons_moitie_de_leur_boite() {
        assert_eq!(FONT_REGIE_CTA, 17.0);
        assert_eq!(FONT_REGIE_ACTION, 16.0);
        // Chaque token vaut la moitie de la hauteur de la boite qu'il habille.
        assert_eq!(FONT_REGIE_CTA, TRANSPORT_H / 2.0);
        assert_eq!(FONT_REGIE_ACTION, BTN_H_MD / 2.0);
        // Les grands boutons dominent l'echelle dense, sans atteindre le titre.
        assert!(FONT_REGIE_ACTION > FONT_UI_SMALL);
        assert!(FONT_REGIE_CTA > FONT_BUTTON);
        assert!(FONT_REGIE_ACTION < FONT_REGIE_CTA);
        assert!(FONT_REGIE_CTA < FONT_TITLE);
        // GEOMETRIE INCHANGEE : la taille intrinseque d'un `egui::Button`
        // (hauteur de galley + 2 x button_padding.y, soit 4 px de chaque cote
        // dans le pied etendu) doit rester SOUS `min_size`, sinon le bouton
        // grandirait. Facteur 1.34 : hauteur de ligne Segoe UI.
        assert!(FONT_REGIE_ACTION * 1.34 + 8.0 <= BTN_H_MD);
        // Les libelles peints (CTA, NOIR) n'ont pas de padding, mais doivent
        // garder de l'air dans leur boite de TRANSPORT_H.
        assert!(FONT_REGIE_CTA * 1.34 < TRANSPORT_H);
        // Les constantes existantes ne bougent pas : aucun autre bouton ne
        // grossit.
        assert_eq!(FONT_BUTTON, 14.0);
        assert_eq!(FONT_UI_SMALL, 12.5);
        assert_eq!(FONT_MONO_MICRO, 10.5);
    }

    #[test]
    fn geometrie_maquette_exacte() {
        assert_eq!(TRANSPORT_H, 34.0);
        assert_eq!(TRANSPORT_CARRE_W, 44.0);
        assert_eq!(CHIP_W, 28.0);
        assert_eq!(CHIP_H, 24.0);
        assert_eq!(SEEK_W_LARGE, 34.0);
        assert_eq!(SEEK_W_PETIT, 30.0);
        assert_eq!(SEEK_H, 20.0);
        assert_eq!(ACTION_BTN_H, 22.0);
        assert_eq!(ACTION_BTN_GAP, 4.0);
        assert_eq!(TABLE_ENTETE_H, 22.0);
        assert_eq!(PILL_H, 24.0);
        assert_eq!(PISTE_MARGE, 2.0);
        assert_eq!(PISTE_H, 28.0);
        // Une piste est exactement sa puce plus ses deux marges : les pieces
        // d'une meme rangee peuvent donc partager PISTE_H sans mesure.
        assert_eq!(PISTE_H, PILL_H + 2.0 * PISTE_MARGE);
        assert!(ACTION_BTN_H < PISTE_H);
        // Les seeks larges portent trois caracteres, les petits deux.
        assert!(SEEK_W_LARGE > SEEK_W_PETIT);
        // Une pastille tient dans un carre de transport.
        assert!(CHIP_H < TRANSPORT_H);
        assert!(CHIP_W < TRANSPORT_CARRE_W);
        // Un bouton d'action tient dans une ligne de table.
        assert!(ACTION_BTN_H < TABLE_LIGNE_H);
        assert!(TABLE_ENTETE_H < TABLE_LIGNE_H);
    }
}
