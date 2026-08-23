//! Carte "Prolonger" du panneau du bas.
//!
//! Une ligne par ecran ACTIF : libelle "Ecran N", duree de la video en cours
//! et boutons de seek relatif -1 m / +1 m / +10 m. Extrait de `ui_bas.rs` sans
//! changement de comportement : meme ordre d'emission des widgets, memes
//! mutations.

use crate::ds::*;
use crate::i18n::{tr, TrKey};
use crate::App;

/// Pose la carte Prolonger dans `ui`, s'il reste au moins un ecran actif.
///
/// `ecrans_actifs` est calcule UNE FOIS par frame par le parent
/// (`ui_panneau_bas`) et passe par reference : ne jamais le recalculer ici,
/// chaque appel coute un aller-retour COM par ecran.
pub(in crate::ui_bas) fn poser(app: &mut App, ui: &mut egui::Ui, ecrans_actifs: &[usize]) {
    if !ecrans_actifs.is_empty() {
        section_separator(ui);
        // Duree de la video en cours par ecran (cache review_durations),
        // calculee AVANT le closure card pour eviter un double emprunt de self.
        // Indexe par la MEME liste que ecrans_actifs (j-ieme entree <->
        // ecrans_actifs[j]), pas par l'indice reel de l'ecran.
        let chemins: Vec<Option<std::path::PathBuf>> = ecrans_actifs
            .iter()
            .map(|&i| {
                app.media
                    .videos
                    .iter()
                    .find(|v| v.screen == i)
                    .map(|v| v.path.clone())
            })
            .collect();
        let durees: Vec<String> = chemins
            .into_iter()
            .map(|p| p.map(|p| app.review_duration(&p)).unwrap_or_default())
            .collect();
        // Par ecran actif : (recul -1 m permis, saut +1 min permis, saut
        // +10 min permis). Un saut qui depasserait la borne de fin
        // (seek_target) grise le bouton ; le recul se grise en debut
        // de lecture (recul_possible) ; pas de video sur l'ecran =
        // les trois grises.
        let seek_ok: Vec<(bool, bool, bool)> = ecrans_actifs
            .iter()
            .map(|&i| {
                app.media
                    .videos
                    .iter()
                    .find(|v| v.screen == i)
                    .map(|v| {
                        let pos = v.position_secs();
                        let duree = v.duration_secs();
                        (
                            crate::video::recul_possible(pos),
                            crate::video::seek_possible(pos, 60, duree),
                            crate::video::seek_possible(pos, 600, duree),
                        )
                    })
                    .unwrap_or((false, false, false))
            })
            .collect();
        card(ui, |ui| {
            // Pas de titre : les lignes "Ecran N" se suffisent (choix utilisateur).
            // i = indice reel de l'ecran (numero affiche = i + 1) ; j = position
            // dans les vecteurs chemins/durees/seek_ok, alignes sur ecrans_actifs.
            for (j, &i) in ecrans_actifs.iter().enumerate() {
                let (okrecul, ok1, ok10) = seek_ok.get(j).copied().unwrap_or((false, false, false));
                ui.horizontal(|ui| {
                    // Hauteur REELLE des boutons +1/+10 (texte Button +
                    // padding vertical) : les slots libelle et duree se
                    // centrent dessus, sinon ils s'alignent trop haut
                    // (egui ne re-centre pas les items poses avant un
                    // item plus haut).
                    let row_h = ui.text_style_height(&egui::TextStyle::Button)
                        + 2.0 * ui.spacing().button_padding.y;
                    // Libelle dans une colonne de largeur FIXE alignee a
                    // gauche : "Ecran 1", "Ecran 2" et "Theme" partagent le
                    // meme bord gauche (demande utilisateur).
                    // Icone Monitor Lucide + numero au lieu de "Ecran N"
                    // (meme icone que la colonne "N ecrans" de la carte de
                    // statut) : libelle plus court (la duree ne chevauche
                    // plus) et neutre pour la future version anglaise. Le
                    // ":" fait partie du libelle : il est rendu inline et
                    // suit donc le numero quelle que soit sa largeur.
                    // Tweak 0.15 calibre visuellement avec l'utilisateur
                    // (0.2 descendait trop le glyphe Lucide, 0.0 et 0.1 le
                    // remontaient trop ; cible = les ":" encadrent le rond
                    // du "d" de "duree"), puis revalide tel quel apres le
                    // passage du libelle a la pile Proportional.
                    label_slot(
                        ui,
                        &format!("{} {} :", char::from(Icon::Monitor), i + 1),
                        FONT_TITLE,
                        row_h,
                        0.15,
                    );
                    // Duree : placee DANS le layout RTL, apres les boutons
                    // (donc a leur gauche), avec un espace fixe. Impossible
                    // de chevaucher les boutons, et comme les boutons sont
                    // identiques sur toutes les lignes, les durees restent
                    // alignees entre elles. Placeholder "durée" grise sans
                    // video, vraie duree en violet sinon.
                    let dur = durees.get(j).map(String::as_str).unwrap_or("");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        // Couleurs ACCENT constantes : un widget
                        // desactive est estompe par egui vers le fond
                        // (rendu violet grise, prefere par
                        // l'utilisateur a un gris explicite).
                        // Ordre d'ajout +10 m, +1 m, -1 m : le layout
                        // RTL inverse l'ordre visuel voulu (-1 m, +1 m,
                        // +10 m de gauche a droite).
                        // Boutons texte seul (Phase 8 : plus de bitmap
                        // +1/+10, meme style que le repli deja present
                        // ci-dessous pour rester coherent visuellement).
                        ui.add_enabled_ui(ok10, |ui| {
                            if small_button_utility(ui, tr(app.interface.lang, TrKey::LabelPlus10m))
                                .clicked()
                            {
                                app.seek_video_on(i, 600);
                            }
                        });
                        ui.add_enabled_ui(ok1, |ui| {
                            if small_button_utility(ui, tr(app.interface.lang, TrKey::LabelPlus1m))
                                .clicked()
                            {
                                app.seek_video_on(i, 60);
                            }
                        });
                        ui.add_enabled_ui(okrecul, |ui| {
                            if small_button_utility(ui, tr(app.interface.lang, TrKey::LabelMoins1m))
                                .clicked()
                            {
                                app.seek_video_on(i, -60);
                            }
                        });
                        // Duree collee aux boutons (seul l'espacement
                        // standard les separe) : en layout RTL, tout
                        // espace ajoute ici pousserait la duree vers la
                        // GAUCHE, contre le ":" du libelle. Espace nul
                        // = duree decalee au maximum vers la droite,
                        // ce qui degage le ":" (demande utilisateur,
                        // le placeholder anglais "duration" etant plus
                        // long que le francais "duree").
                        let texte = if dur.is_empty() {
                            egui::RichText::new(tr(
                                app.interface.lang,
                                TrKey::LabelDureePlaceholder,
                            ))
                            .size(FONT_BODY)
                            .color(ui.visuals().weak_text_color())
                        } else {
                            egui::RichText::new(dur)
                                .size(FONT_BODY)
                                .color(ui.visuals().hyperlink_color)
                        };
                        ui.add(egui::Label::new(texte).extend());
                    });
                });
            }
        });
    }
}
