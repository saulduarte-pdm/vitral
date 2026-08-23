use egui::{Color32, FontFamily, FontId, Rounding, TextStyle};

/// FontId de la famille d'accent (Bahnschrift, voir install_fonts), reservee au
/// SEUL titre "Vitral" (`src/ui_central.rs`). Elle ne sert plus aux libelles
/// forts "Ecran N" et "Theme", passes a la police proportionnelle au lot F1.
pub fn accent_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("accent".into()))
}

/// Configure le style global (coins, couleurs d'accent, padding boutons) pour les
/// deux themes (clair et sombre). A appeler une seule fois au demarrage.
pub fn apply_style(ctx: &egui::Context) {
    let rounding = Rounding::same(RADIUS);

    // Reglages communs aux deux themes (coins, selection, padding).
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        ctx.style_mut_of(theme, |style| {
            // Coins arrondis sur tous les etats de widget.
            style.visuals.widgets.noninteractive.rounding = rounding;
            style.visuals.widgets.inactive.rounding = rounding;
            style.visuals.widgets.hovered.rounding = rounding;
            style.visuals.widgets.active.rounding = rounding;
            style.visuals.widgets.open.rounding = rounding;
            style.visuals.window_rounding = rounding;
            style.visuals.menu_rounding = rounding;
            // Couleur d'accent : selection et liens.
            style.visuals.selection.bg_fill = ACCENT;
            style.visuals.hyperlink_color = ACCENT;
            // Padding boutons plus respirants (Windows 11).
            style.spacing.button_padding = egui::vec2(12.0, 6.0);
            // Echelle typographique cible du chantier de remise en ordre
            // (docs/PRD.md, decision "Typographie") : trois valeurs de role,
            // pas une de plus. Les ecrans gardent encore TEXT_HEADING/TEXT_BODY
            // et les echelles intermediaires le temps de leur propre tranche de
            // destylisation (docs/PLAN.md, Phases 3 a 7) ; seul le style global
            // adopte deja FONT_TITLE/FONT_BODY/FONT_BUTTON.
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
    }

    // Reglages sombres uniquement : fond quasi noir, widgets sur SURFACE.
    ctx.style_mut_of(egui::Theme::Dark, |style| {
        // Fond de fenetre et de panneau quasi noir (#0A0A0A).
        style.visuals.panel_fill = BG;
        style.visuals.window_fill = BG;
        // Fond legerement visible pour les cartes (#2E2E2E).
        style.visuals.faint_bg_color = SURFACE_2;
        // Fond extremement sombre pour les champs de saisie (#181818).
        style.visuals.extreme_bg_color = Color32::from_rgb(24, 24, 24);
        // Boutons inactifs plus lumineux que les cartes (#444444), texte eclairci :
        // les boutons neutres ressortent au lieu de se fondre dans le gris.
        style.visuals.widgets.inactive.weak_bg_fill = Color32::from_rgb(68, 68, 68);
        style.visuals.widgets.inactive.bg_fill = Color32::from_rgb(68, 68, 68);
        style.visuals.widgets.inactive.fg_stroke.color = Color32::from_gray(225);
        // Survol : legerement plus clair.
        style.visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(84, 84, 84);
        style.visuals.widgets.hovered.fg_stroke.color = Color32::from_gray(245);
        // Actif : encore plus clair.
        style.visuals.widgets.active.weak_bg_fill = Color32::from_rgb(100, 100, 100);
        style.visuals.widgets.active.fg_stroke.color = Color32::from_gray(255);
    });
}

// Semantic color palette
pub const COLOR_ERROR: Color32 = Color32::from_rgb(220, 38, 38);

/// Jeton semantique "avertissement / vide" (docs/DESIGN.md, section Color) :
/// #EAB308, ambre - distinct de `PRIMARY`/`CTA` (#FD723B) pour que la regle
/// des deux couleurs reste vraie (l'orange de marque n'est jamais utilise
/// hors Demarrer/Arreter). Introduit en Phase 5 (zone centrale, seule
/// consommatrice de COLOR_WARNING/COLOR_EMPTY a l'epoque de cette conversion).
pub const AMBER: Color32 = Color32::from_rgb(234, 179, 8);
pub const COLOR_WARNING: Color32 = AMBER;
pub const COLOR_EMPTY: Color32 = AMBER;

/// Couleur primaire : orange maquette #FD723B (Demarrer, Arreter).
pub const PRIMARY: Color32 = Color32::from_rgb(253, 114, 59);

// Etats d'interaction du bouton primaire. Le bouton Demarrer/Arreter est
// peint a la main et ne passe pas par style.interact() : sans ces trois
// nuances il gardait PRIMARY en toute circonstance, donc aucun survol et
// aucun etat enfonce. L'utilisateur ne percevait pas que son clic avait
// porte et cliquait de nouveau, ce qui rebasculait l'etat.
/// Survol du bouton primaire : orange eclairci.
pub const PRIMARY_HOVER: Color32 = Color32::from_rgb(255, 140, 92);
/// Bouton primaire enfonce : orange assombri.
pub const PRIMARY_ACTIVE: Color32 = Color32::from_rgb(206, 86, 38);
/// Bouton primaire inerte (action lourde en cours) : orange eteint.
pub const PRIMARY_INERTE: Color32 = Color32::from_rgb(150, 78, 48);
/// Texte du bouton primaire inerte : blanc attenue.
pub const TEXT_SUR_PRIMARY_INERTE: Color32 = Color32::from_rgb(216, 216, 216);

// Accent : violet maquette #AE72F8 (actions utilitaires : navigation, revoir, gestion dossiers).
// Sert aussi a la selection et aux liens via apply_style.
pub const ACCENT: Color32 = Color32::from_rgb(174, 114, 248);

/// Glyphe etoile deja favorite : or #FDC500. Distinct de `AMBER` (#EAB308,
/// avertissement / vide) : meme famille chaude, role different.
pub const FAVORI: Color32 = Color32::from_rgb(253, 197, 0);

// Fond des boutons neutres et des cartes (#2E2E2E, theme sombre).
pub const SURFACE: Color32 = Color32::from_rgb(46, 46, 46);

// Fond de fenetre quasi noir (#0A0A0A, theme sombre).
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
pub const SURFACE_2: Color32 = SURFACE;

/// Jeton "cta" : action Demarrer/Arreter, orange #FD723B. Alias de role pour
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
pub const WINDOW_MIN_W: f32 = 520.0;
// Largeur de la fenetre en mode compact (maquette plus etroite que le mode etendu).
pub const COMPACT_W: f32 = 400.0;
// Plafond de largeur de la fenetre quand la revue (historique en
// cours/precedentes) est ouverte : la largeur reelle s'ajuste a la ligne la
// plus longue (App::review_needed_w) sans depasser ce plafond ni la zone de
// travail, pour rester lisible sans espace vide superflu.
pub const REVIEW_W: f32 = 640.0;
// Respiration ajoutee a droite du texte dans la largeur ajustee de la revue.
pub const REVIEW_SLACK_W: f32 = 8.0;
pub const WINDOW_MIN_H: f32 = 180.0;
// Largeur minimale contextuelle de la page Parametres (contenu dense : carte
// Profils, lignes Raccourcis) - s'applique par-dessus COMPACT_W/WINDOW_MIN_W
// quand cette vue est ouverte, sans modifier ces deux constantes ni la
// hauteur de fenetre (voir app_update.rs, calcul de `desired`).
pub const PARAMS_MIN_W: f32 = 560.0;
pub const TRAY_MARGIN: f32 = 8.0;

// Vertical spacing
pub const SPACING_XS: f32 = 4.0;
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
pub const RADIUS: f32 = 8.0;

// Hauteur minimale des gros boutons pleine largeur (Demarrer/Arreter, dossiers).
pub const BTN_H_LG: f32 = 38.0;

// Hauteur minimale des boutons de navigation a demi-largeur (Fond suivant, etc.).
pub const BTN_H_MD: f32 = 32.0;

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
        // confondu avec l'orange de marque reserve a Demarrer/Arreter.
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
        // d'avertissement et de l'orange de marque.
        assert_eq!(FAVORI, Color32::from_rgb(253, 197, 0));
        assert_eq!(FAVORI.r(), 253);
        assert_eq!(FAVORI.g(), 197);
        assert_eq!(FAVORI.b(), 0);
        assert_ne!(FAVORI, AMBER);
        assert_ne!(FAVORI, PRIMARY);
    }

    #[test]
    fn primary_is_orange() {
        // Orange maquette #FD723B : rouge dominant, puis vert, puis bleu faible.
        assert_eq!(PRIMARY, Color32::from_rgb(253, 114, 59));
        assert!(PRIMARY.r() > PRIMARY.g());
        assert!(PRIMARY.g() > PRIMARY.b());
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
    fn spacing_ordered() {
        assert!(SPACING_XS < SPACING_SM);
        assert!(SPACING_SM < SPACING_MD);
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
        assert_eq!(RADIUS, 8.0);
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
        assert_eq!(CTA, Color32::from_rgb(253, 114, 59));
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
}
