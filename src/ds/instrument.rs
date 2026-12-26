//! Design system « Instrument » : jetons et pieces peintes de l'interface
//! Moderne. Les valeurs viennent des maquettes (voir docs/DESIGN.md).
//!
//! Regle d'etat : jamais une couleur seule. Un temoin, un mot ou un nom
//! accessible accompagne toujours la teinte.

use super::icons::Icon;
use super::palette::{palette_ui, Palette};
use super::widgets::{elide_fin_px, elide_start_px};
use egui::{Color32, FontId, Rect, Response, Rounding, Sense, Stroke, Ui, Vec2};

/// Largeur de la vue compacte Moderne (Legacy garde `COMPACT_W`).
pub const MODERNE_COMPACT_W: f32 = 512.0;
pub const IN_MARGE: f32 = 12.0;
pub const IN_GAP: f32 = 8.0;
pub const IN_GAP_XS: f32 = 4.0;
/// Hauteurs des commandes : petite, courante, transport.
pub const IN_H_S: f32 = 28.0;
pub const IN_H: f32 = 32.0;
pub const IN_H_L: f32 = 40.0;
/// Rangee de texte simple (nom de fichier, ligne d'aide).
pub const IN_H_TEXTE: f32 = 16.0;
/// Rangee du compteur d'une voie.
pub const IN_H_COMPTEUR: f32 = 24.0;
pub const IN_H_TABLE: f32 = 36.0;
const IN_RAYON: f32 = 3.0;
const IN_TEMOIN: f32 = 6.0;
const IN_ICONE: f32 = 16.0;
const INSTRUMENT_MEM_ID: &str = "vitral.instrument";

pub const IN_F_TITRE: f32 = 18.0;
pub const IN_F_CORPS: f32 = 14.0;
pub const IN_F_PETIT: f32 = 12.0;
pub const IN_F_CAPS: f32 = 11.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Instrument {
    pub panneau: Color32,
    pub releve: Color32,
    pub releve_survol: Color32,
    pub enfonce: Color32,
    pub filet: Color32,
    pub filet_fort: Color32,
    pub encre: Color32,
    pub encre_2: Color32,
    pub encre_3: Color32,
    pub signal: Color32,
    pub signal_survol: Color32,
    pub signal_enfonce: Color32,
    pub sur_signal: Color32,
    pub signal_temoin: Color32,
    pub alerte: Color32,
    pub danger: Color32,
    pub ok: Color32,
    pub info: Color32,
    /// VID et sauts avant : cuivre fixe, oppose au bleu de `info`.
    pub avant: Color32,
    pub favori: Color32,
    /// Encre sur un aplat vif (etiquette, bouton en vigueur).
    pub sur_vif: Color32,
    /// Fond d'une ligne en cours et du bouton principal cerne.
    pub trace: Color32,
    pub trace_survol: Color32,
    /// Ecart entre les touches de transport. A largeur egale, un vide gris
    /// entre deux touches blanches parait plus large qu'un vide noir entre
    /// deux touches sombres : le theme Jour le resserre.
    pub ecart_touches: f32,
    pub sol: Color32,
}

const fn rgb(h: u32) -> Color32 {
    Color32::from_rgb((h >> 16) as u8, (h >> 8) as u8, h as u8)
}

impl Instrument {
    pub const NUIT: Self = Self {
        sol: rgb(0x121314),
        panneau: rgb(0x191A1C),
        releve: rgb(0x292B2F),
        releve_survol: rgb(0x36393F),
        enfonce: rgb(0x42464D),
        filet: rgb(0x3D4046),
        filet_fort: rgb(0x7D8086),
        encre: rgb(0xF5F4F1),
        encre_2: rgb(0xC2C0BA),
        encre_3: rgb(0x6E6D69),
        signal: rgb(0xC45131),
        signal_survol: rgb(0xA84D33),
        signal_enfonce: rgb(0x9B4631),
        sur_signal: Color32::WHITE,
        signal_temoin: rgb(0xF07A58),
        alerte: rgb(0xF0C535),
        danger: rgb(0xFF6B61),
        ok: rgb(0x6FCF8E),
        info: rgb(0x6AAEFF),
        avant: rgb(0xF07A58),
        favori: rgb(0xAB8DFA),
        sur_vif: rgb(0x121314),
        trace: rgb(0x3A1F18),
        trace_survol: rgb(0x4A261C),
        ecart_touches: IN_GAP,
    };

    pub const JOUR: Self = Self {
        sol: rgb(0xECECEA),
        panneau: rgb(0xF6F6F4),
        releve: Color32::WHITE,
        releve_survol: rgb(0xE9E9E6),
        enfonce: rgb(0xDEDEDA),
        filet: rgb(0xC4C4BF),
        filet_fort: rgb(0x7C7C76),
        encre: rgb(0x1A1A19),
        encre_2: rgb(0x585854),
        encre_3: rgb(0xA3A39D),
        signal: rgb(0xC45131),
        signal_survol: rgb(0xA84D33),
        signal_enfonce: rgb(0x9B4631),
        sur_signal: Color32::WHITE,
        signal_temoin: rgb(0xB0432A),
        alerte: rgb(0x7A5F00),
        danger: rgb(0xB42318),
        ok: rgb(0x1B7137),
        info: rgb(0x1F5FAD),
        avant: rgb(0xB0432A),
        favori: rgb(0x6840C2),
        sur_vif: Color32::WHITE,
        trace: rgb(0xF8E3DC),
        trace_survol: rgb(0xFBEDE8),
        ecart_touches: IN_GAP_XS,
    };

    /// Range les jetons personnalises pour `de`, a cote de la palette.
    pub fn poser_perso(self, ctx: &egui::Context) {
        ctx.data_mut(|d| d.insert_temp(egui::Id::new(INSTRUMENT_MEM_ID), self));
    }

    /// Theme de la palette posee par `apply_style`.
    pub fn de(ui: &Ui) -> Self {
        let palette = palette_ui(ui);
        if palette.accent_libre {
            ui.data(|d| d.get_temp(egui::Id::new(INSTRUMENT_MEM_ID)))
                .unwrap_or(Self::NUIT)
        } else if palette == Palette::instrument_jour() {
            Self::JOUR
        } else {
            Self::NUIT
        }
    }
}

/// Etat d'un temoin : la forme change avec la couleur (creux, anneau, plein).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Voyant {
    Eteint,
    Pause,
    Allume,
    Alerte,
    Erreur,
    Info,
}

fn peindre_voyant(ui: &Ui, centre: egui::Pos2, voyant: Voyant) {
    let ins = Instrument::de(ui);
    let r = IN_TEMOIN / 2.0;
    let creux = |epaisseur: f32, couleur: Color32| {
        ui.painter()
            .circle_stroke(centre, r - epaisseur / 2.0, Stroke::new(epaisseur, couleur));
    };
    let plein = |couleur: Color32| {
        ui.painter().circle_filled(centre, r, couleur);
    };
    match voyant {
        Voyant::Eteint => creux(1.0, ins.filet_fort),
        Voyant::Pause => creux(2.0, ins.alerte),
        Voyant::Allume => plein(ins.signal_temoin),
        Voyant::Alerte => plein(ins.alerte),
        Voyant::Erreur => plein(ins.danger),
        Voyant::Info => plein(ins.info),
    }
}

pub fn voyant(ui: &mut Ui, etat: Voyant) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(IN_TEMOIN), Sense::hover());
    peindre_voyant(ui, rect.center(), etat);
}

/// Anneau de focus clavier, identique sur toutes les pieces.
pub fn anneau_focus(ui: &Ui, rect: Rect, resp: &Response) {
    if resp.has_focus() {
        // Au-dessus des boutons suivants, qui rogneraient l'anneau.
        let calque = egui::LayerId::new(egui::Order::Foreground, egui::Id::new("anneau_focus"));
        ui.painter().clone().with_layer_id(calque).rect_stroke(
            rect.expand(2.0),
            Rounding::same(IN_RAYON + 2.0),
            Stroke::new(2.0, Instrument::de(ui).encre),
        );
    }
}

fn largeur_texte(ui: &Ui, texte: &str, font: &FontId) -> f32 {
    ui.fonts(|f| {
        f.layout_no_wrap(texte.to_owned(), font.clone(), Color32::PLACEHOLDER)
            .size()
            .x
    })
}

/// Etoile pleine : Lucide n'a que le contour, et l'etat ne doit pas tenir a
/// la seule couleur.
fn etoile_pleine(ui: &Ui, centre: egui::Pos2, couleur: Color32) {
    let mut maillage = egui::Mesh::default();
    maillage.colored_vertex(centre, couleur);
    for i in 0..10_u32 {
        let r = if i % 2 == 0 { 7.0 } else { 3.2 };
        let a = std::f32::consts::PI * (i as f32 / 5.0 - 0.5);
        maillage.colored_vertex(centre + egui::vec2(a.cos(), a.sin()) * r, couleur);
        maillage.add_triangle(0, 1 + i, 1 + (i + 1) % 10);
    }
    ui.painter().add(egui::Shape::mesh(maillage));
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fond {
    Releve,
    /// Transparent au repos.
    Discret,
    /// Cuivre plein : « Poser ».
    Plein,
    /// Cerne et ecrit en cuivre, comme dans Legacy : Arreter, Demarrer.
    Cerne,
    /// Cerne et ecrit en rouge : Quitter.
    Danger,
}

/// Bouton peint : icone et texte facultatifs, dans cet ordre.
pub struct Touche<'a> {
    texte: &'a str,
    icone: Option<Icon>,
    engagee: bool,
    fond: Fond,
    h: f32,
    largeur: Option<f32>,
    largeur_max: f32,
    encre: Option<Color32>,
    mono: bool,
    actif: bool,
    nom: Option<&'a str>,
    enfoncee: Option<bool>,
}

impl<'a> Touche<'a> {
    pub fn texte(texte: &'a str) -> Self {
        Self {
            texte,
            icone: None,
            engagee: false,
            fond: Fond::Releve,
            h: IN_H_S,
            largeur: None,
            largeur_max: f32::INFINITY,
            encre: None,
            mono: false,
            actif: true,
            nom: None,
            enfoncee: None,
        }
    }

    /// Bouton sans texte : `nom` sert d'infobulle et de nom accessible.
    pub fn icone(icone: Icon, nom: &'a str) -> Self {
        Self {
            icone: Some(icone),
            nom: Some(nom),
            ..Self::texte("")
        }
    }

    pub fn avec_icone(mut self, icone: Icon) -> Self {
        self.icone = Some(icone);
        self
    }

    /// Commande en vigueur (Pause, Noir) : aplat jaune.
    pub fn engagee(mut self, engagee: bool) -> Self {
        self.engagee = engagee;
        self.enfoncee(engagee)
    }

    pub fn fond(mut self, fond: Fond) -> Self {
        self.fond = fond;
        self
    }

    pub fn haute(mut self, h: f32) -> Self {
        self.h = h;
        self
    }

    pub fn large(mut self, w: f32) -> Self {
        self.largeur = Some(w);
        self
    }

    pub fn au_plus(mut self, w: f32) -> Self {
        self.largeur_max = w;
        self
    }

    pub fn encre(mut self, encre: Color32) -> Self {
        self.encre = Some(encre);
        self
    }

    pub fn mono(mut self) -> Self {
        self.mono = true;
        self
    }

    pub fn actif(mut self, actif: bool) -> Self {
        self.actif = actif;
        self
    }

    pub fn nom(mut self, nom: &'a str) -> Self {
        self.nom = Some(nom);
        self
    }

    /// Bouton a bascule : l'etat est annonce aux lecteurs d'ecran.
    pub fn enfoncee(mut self, enfoncee: bool) -> Self {
        self.enfoncee = Some(enfoncee);
        self
    }

    fn police(&self) -> FontId {
        if self.mono {
            FontId::monospace(IN_F_PETIT)
        } else {
            FontId::proportional(IN_F_CORPS)
        }
    }

    fn marge(&self) -> f32 {
        if self.h >= IN_H {
            12.0
        } else {
            8.0
        }
    }

    pub fn poser(self, ui: &mut Ui) -> Response {
        let ins = Instrument::de(ui);
        let police = self.police();
        let icone_w = if self.icone.is_some() { IN_ICONE } else { 0.0 };
        let texte_w = if self.texte.is_empty() {
            0.0
        } else {
            largeur_texte(ui, self.texte, &police)
        };
        let n = [icone_w, texte_w].iter().filter(|w| **w > 0.0).count();
        let ecarts = n.saturating_sub(1) as f32 * IN_GAP;
        let contenu = icone_w + texte_w + ecarts;
        let seule = self.texte.is_empty();
        let naturelle = if seule {
            self.h
        } else {
            (contenu + 2.0 * self.marge()).max(self.h)
        };
        let w = self
            .largeur
            .unwrap_or(naturelle)
            .min(self.largeur_max)
            .max(self.h);
        let sens = if self.actif {
            Sense::click()
        } else {
            Sense::hover()
        };
        let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, self.h), sens);
        if ui.is_rect_visible(rect) {
            self.peindre(ui, ins, rect, &resp, police, contenu);
        }
        let nom = self.nom.unwrap_or(self.texte).to_owned();
        let actif = self.actif;
        let enfoncee = self.enfoncee;
        resp.widget_info(|| match enfoncee {
            Some(etat) => {
                egui::WidgetInfo::selected(egui::WidgetType::Button, actif, etat, nom.clone())
            }
            None => egui::WidgetInfo::labeled(egui::WidgetType::Button, actif, nom.clone()),
        });
        let resp = if self.actif {
            resp.on_hover_cursor(egui::CursorIcon::PointingHand)
        } else {
            resp
        };
        match self.nom {
            Some(nom) => resp.on_hover_text(nom),
            None => resp,
        }
    }

    fn peindre(
        &self,
        ui: &Ui,
        ins: Instrument,
        rect: Rect,
        resp: &Response,
        police: FontId,
        contenu: f32,
    ) {
        let enfonce = resp.is_pointer_button_down_on();
        let (repos, survol, bas, filet) = match self.fond {
            Fond::Releve => (ins.releve, ins.releve_survol, ins.enfonce, ins.filet),
            Fond::Discret => (
                Color32::TRANSPARENT,
                ins.releve_survol,
                ins.enfonce,
                Color32::TRANSPARENT,
            ),
            Fond::Plein => (
                ins.signal,
                ins.signal_survol,
                ins.signal_enfonce,
                ins.signal,
            ),
            Fond::Cerne => (
                ins.trace,
                ins.trace_survol,
                ins.trace_survol,
                ins.signal_temoin,
            ),
            Fond::Danger => (ins.releve, ins.releve_survol, ins.enfonce, ins.danger),
        };
        // Bouton a bascule en vigueur : sa couleur passe de l'encre au fond.
        let vif = match self.enfoncee {
            // Jaune franc dans les deux themes : en Jour, `alerte` est un texte
            // fonce qui donnerait un aplat olive.
            Some(true) if self.engagee || self.encre == Some(ins.alerte) => {
                Some((Instrument::NUIT.alerte, Instrument::NUIT.sur_vif))
            }
            Some(true) => self.encre.map(|c| (c, ins.sur_vif)),
            _ => None,
        };
        let fond = if !self.actif {
            Color32::TRANSPARENT
        } else if let Some((vif, _)) = vif {
            vif
        } else if enfonce {
            bas
        } else if resp.hovered() {
            survol
        } else {
            repos
        };
        // L'aplat couvre le survol : un cadre d'encre le remplace.
        let cadre = match vif {
            Some(_) if self.actif && resp.hovered() => Stroke::new(1.0, ins.encre),
            Some((vif, _)) if self.actif => Stroke::new(1.0, vif),
            _ if !self.actif => Stroke::new(1.0, ins.filet),
            _ => Stroke::new(1.0, filet),
        };
        ui.painter()
            .rect(rect.shrink(0.5), Rounding::same(IN_RAYON), fond, cadre);
        anneau_focus(ui, rect, resp);

        let encre = if !self.actif {
            ins.encre_3
        } else if self.fond == Fond::Plein {
            ins.sur_signal
        } else if let Some((_, sur)) = vif {
            sur
        } else if self.fond == Fond::Cerne {
            ins.signal_temoin
        } else if self.fond == Fond::Danger {
            ins.danger
        } else {
            self.encre.unwrap_or(ins.encre)
        };
        let marge = self.marge().min((rect.width() - contenu).max(0.0) / 2.0);
        let mut x = (rect.center().x - contenu / 2.0).max(rect.left() + marge);
        let y = rect.center().y;
        if let Some(icone) = self.icone {
            let centre = egui::pos2(x + IN_ICONE / 2.0, y);
            if matches!(icone, Icon::Star) && self.enfoncee == Some(true) {
                etoile_pleine(ui, centre, encre);
            } else {
                ui.painter().text(
                    centre,
                    egui::Align2::CENTER_CENTER,
                    char::from(icone),
                    FontId::proportional(IN_ICONE),
                    encre,
                );
            }
            x += IN_ICONE + IN_GAP;
        }
        if !self.texte.is_empty() {
            let place = (rect.right() - 4.0 - x).max(0.0);
            let affiche = elide_fin_px(self.texte, place, &|s| largeur_texte(ui, s, &police));
            ui.painter().text(
                egui::pos2(x, y),
                egui::Align2::LEFT_CENTER,
                affiche,
                police,
                encre,
            );
        }
    }
}

/// Rangee de hauteur fixe, de gauche a droite, centree verticalement.
pub fn rangee<R>(ui: &mut Ui, h: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    let taille = egui::vec2(ui.available_width(), h);
    ui.allocate_ui_with_layout(
        taille,
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.set_min_size(taille);
            ui.spacing_mut().item_spacing.x = IN_GAP;
            add(ui)
        },
    )
    .inner
}

/// Groupe cale a droite ; le premier element pose est le plus a droite.
pub fn a_droite<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), add)
        .inner
}

/// Groupe de largeur fixe, de gauche a droite, a poser dans `a_droite` : Tab
/// suit l'ordre de creation, donc ici l'ordre de lecture.
pub fn groupe<R>(ui: &mut Ui, w: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    let taille = egui::vec2(w, ui.available_height());
    let sens = egui::Layout::left_to_right(egui::Align::Center);
    ui.allocate_ui_with_layout(taille, sens, |ui| {
        ui.set_min_width(w);
        add(ui)
    })
    .inner
}

/// Largeur que prendra un bouton de texte seul, haut de `h`.
pub fn largeur_bouton(ui: &Ui, texte: &str, h: f32) -> f32 {
    let marge = Touche::texte(texte).haute(h).marge();
    (largeur_texte(ui, texte, &FontId::proportional(IN_F_CORPS)) + 2.0 * marge).max(h)
}

/// Panneau sans filet : bande (marge verticale nulle) ou voie.
pub fn panneau<R>(ui: &mut Ui, marge_y: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::none()
        .fill(Instrument::de(ui).panneau)
        .rounding(Rounding::same(IN_RAYON))
        .inner_margin(egui::Margin::symmetric(IN_MARGE, marge_y))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = IN_GAP_XS;
            add(ui)
        })
        .inner
}

pub fn filet(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter()
        .rect_filled(rect, 0.0, Instrument::de(ui).filet);
}

fn poser_texte(ui: &mut Ui, texte: &str, font: FontId, couleur: Color32) -> Response {
    ui.add(
        egui::Label::new(egui::RichText::new(texte).font(font).color(couleur))
            .selectable(false)
            .extend(),
    )
}

pub fn texte(ui: &mut Ui, texte: &str, taille: f32, couleur: Color32) -> Response {
    poser_texte(ui, texte, FontId::proportional(taille), couleur)
}

pub fn donnee(ui: &mut Ui, texte: &str, taille: f32, couleur: Color32) -> Response {
    poser_texte(ui, texte, FontId::monospace(taille), couleur)
}

fn job_capitales(texte: &str, couleur: Color32) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::single_section(
        texte.to_owned(),
        egui::TextFormat {
            font_id: FontId::monospace(IN_F_CAPS),
            color: couleur,
            extra_letter_spacing: 0.9,
            ..Default::default()
        },
    );
    job.wrap.max_width = f32::INFINITY;
    job
}

/// Mot d'etat en capitales espacees.
pub fn capitales(ui: &mut Ui, texte: &str, couleur: Color32) -> Response {
    ui.add(
        egui::Label::new(job_capitales(texte, couleur))
            .selectable(false)
            .extend(),
    )
}

/// Texte borne a la largeur restante, coupe a la fin ; entier au survol.
pub fn texte_borne(ui: &mut Ui, texte: &str, taille: f32, couleur: Color32) -> Response {
    let font = FontId::proportional(taille);
    let place = (ui.available_width() - 1.0).max(0.0);
    let affiche = elide_fin_px(texte, place, &|s| largeur_texte(ui, s, &font));
    let coupe = affiche != texte;
    let resp = poser_texte(ui, &affiche, font, couleur);
    if coupe {
        resp.on_hover_text(texte)
    } else {
        resp
    }
}

/// Nom de fichier coupe au debut, pour garder numero et extension lisibles.
/// Le chemin complet est au survol.
pub fn nom_fichier(ui: &mut Ui, chemin: &std::path::Path, couleur: Color32) -> Response {
    let nom = chemin
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let font = FontId::proportional(IN_F_PETIT);
    let place = (ui.available_width() - 1.0).max(0.0);
    let affiche = elide_start_px(&nom, place, &|s| largeur_texte(ui, s, &font));
    poser_texte(ui, &affiche, font, couleur).on_hover_text(chemin.display().to_string())
}

/// Etiquette de type (VID / IMG) : aplat de la couleur du media.
pub fn etiquette(ui: &mut Ui, texte: &str, couleur: Color32) {
    let ins = Instrument::de(ui);
    let font = FontId::monospace(IN_F_CAPS);
    let w = largeur_texte(ui, texte, &font) + 10.0;
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, IN_H_TEXTE), Sense::hover());
    ui.painter()
        .rect_filled(rect, Rounding::same(IN_RAYON), couleur);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        texte,
        font,
        ins.sur_vif,
    );
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, texte));
}

/// Piste segmentee a choix exclusif. Rend l'index clique.
pub fn segments(ui: &mut Ui, libelles: &[&str], choisi: usize) -> Option<usize> {
    let ins = Instrument::de(ui);
    let font = FontId::proportional(IN_F_CORPS);
    let total = libelles.len().max(1) as f32;
    let place = (ui.available_width() - 4.0 - 2.0 * (total - 1.0)).max(0.0);
    let voulues: Vec<f32> = libelles
        .iter()
        .map(|l| largeur_texte(ui, l, &font) + 24.0)
        .collect();
    let somme: f32 = voulues.iter().sum();
    let echelle = (place / somme.max(1.0)).min(1.0);
    let mut clique = None;
    let w = somme * echelle + 4.0 + 2.0 * (total - 1.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(w, IN_H), Sense::hover());
    ui.painter().rect(
        rect.shrink(0.5),
        Rounding::same(IN_RAYON),
        ins.panneau,
        Stroke::new(1.0, ins.filet_fort),
    );
    let mut x = rect.left() + 2.0;
    for (i, (libelle, voulue)) in libelles.iter().zip(&voulues).enumerate() {
        let case = Rect::from_min_size(
            egui::pos2(x, rect.top() + 2.0),
            egui::vec2(voulue * echelle, IN_H_S),
        );
        x = case.right() + 2.0;
        let resp = ui.interact(case, ui.id().with(("segment", *libelle)), Sense::click());
        let actif = i == choisi;
        let (fond, encre) = if actif {
            (ins.signal, ins.sur_signal)
        } else if resp.is_pointer_button_down_on() {
            (ins.enfonce, ins.encre)
        } else if resp.hovered() {
            (ins.releve_survol, ins.encre)
        } else {
            (Color32::TRANSPARENT, ins.encre_2)
        };
        ui.painter()
            .rect_filled(case, Rounding::same(IN_RAYON - 1.0), fond);
        let affiche = elide_fin_px(libelle, case.width() - 8.0, &|s| {
            largeur_texte(ui, s, &font)
        });
        ui.painter().text(
            case.center(),
            egui::Align2::CENTER_CENTER,
            affiche,
            font.clone(),
            encre,
        );
        anneau_focus(ui, case, &resp);
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, actif, *libelle)
        });
        if resp.clicked() && !actif {
            clique = Some(i);
        }
    }
    clique
}

/// Ligne de liste cliquable sur toute sa largeur, `add` peint son contenu.
/// `nom` la decrit aux lecteurs d'ecran.
pub fn ligne_choix(ui: &mut Ui, actif: bool, nom: &str, add: impl FnOnce(&mut Ui)) -> Response {
    let ins = Instrument::de(ui);
    let sens = if actif {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), IN_H_TABLE), sens);
    if ui.is_rect_visible(rect) {
        if actif && resp.is_pointer_button_down_on() {
            ui.painter().rect_filled(rect, 0.0, ins.enfonce);
        } else if actif && resp.hovered() {
            ui.painter().rect_filled(rect, 0.0, ins.releve_survol);
        }
        ui.painter().hline(
            rect.x_range(),
            rect.bottom() - 0.5,
            Stroke::new(1.0, ins.filet),
        );
        let mut contenu = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(rect.shrink2(egui::vec2(8.0, 0.0)))
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        contenu.spacing_mut().item_spacing.x = IN_GAP;
        add(&mut contenu);
        if resp.has_focus() {
            ui.painter().rect_stroke(
                rect.shrink(1.0),
                Rounding::same(IN_RAYON),
                Stroke::new(2.0, ins.encre),
            );
        }
    }
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, actif, nom));
    if actif {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ds::palette::contraste;

    #[test]
    fn les_textes_porteurs_de_sens_passent_aa() {
        for ins in [Instrument::NUIT, Instrument::JOUR] {
            for encre in [
                ins.encre,
                ins.encre_2,
                ins.ok,
                ins.info,
                ins.danger,
                ins.alerte,
                ins.signal_temoin,
            ] {
                let c = contraste(encre, ins.panneau);
                assert!(c >= 4.5, "{encre:?} : {c}");
            }
            assert!(contraste(ins.sur_signal, ins.signal) >= 4.5);
            for aplat in [ins.signal_temoin, ins.info, ins.alerte] {
                assert!(contraste(ins.sur_vif, aplat) >= 4.5, "{aplat:?}");
            }
            for fond in [ins.trace, ins.trace_survol] {
                assert!(contraste(ins.signal_temoin, fond) >= 4.5, "{fond:?}");
            }
            // Icones seules : seuil des elements graphiques.
            for aplat in [ins.favori, ins.danger] {
                assert!(contraste(ins.sur_vif, aplat) >= 3.0, "{aplat:?}");
                assert!(contraste(aplat, ins.releve) >= 3.0, "{aplat:?}");
            }
            assert!(contraste(ins.filet_fort, ins.panneau) >= 3.0);
        }
    }

    #[test]
    fn le_sol_suit_la_palette_partagee() {
        assert_eq!(Instrument::NUIT.sol, Palette::instrument_nuit().bg);
        assert_eq!(Instrument::JOUR.sol, Palette::instrument_jour().bg);
        assert_eq!(Instrument::NUIT.panneau, Palette::instrument_nuit().surface);
    }

    #[test]
    fn la_largeur_moderne_ne_touche_pas_legacy() {
        assert_eq!(MODERNE_COMPACT_W, 512.0);
        assert_eq!(crate::ds::COMPACT_W, 480.0);
    }
}
