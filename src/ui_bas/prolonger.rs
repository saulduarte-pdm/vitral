//! Carte "Prolonger" du panneau du bas.
//!
//! Une ligne par ecran ACTIF : libelle, duree, favori, ban, et seeks
//! type magnetoscope (un chevron = 1 min, deux = 10 min). L'unite
//! « minutes » est au survol. Compact et etendu partagent ce dessin.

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
        // Clone : les handlers favori/ban/seek mutent `app` dans le
        // closure ; un emprunt de `current_batch` traverserait ces appels.
        let courants = app.media.current_batch.clone();
        let etats: Vec<EtatsLigneEcran> = ecrans_actifs
            .iter()
            .map(|&i| {
                let fond = courants.get(i).filter(|p| !p.as_os_str().is_empty());
                let a_un_fond = fond.is_some();
                let video = app
                    .media
                    .videos
                    .iter()
                    .find(|v| v.screen == i)
                    .map(|v| (v.position_secs(), v.duration_secs()));
                appliquer_verrou_stop(etats_ligne_ecran(a_un_fond, video), app.rotation.ecran_noir)
            })
            .collect();
        card(ui, |ui| {
            // Pas de titre « minutes » en compact : un `right_to_left`
            // sans hauteur bornee occupait TOUT l'espace restant du
            // panneau (vide enorme, rangees seek coupees en bas).
            // L'unite reste dans le tooltip des chevrons.
            // Pas de titre de carte : les lignes "Ecran N" se suffisent.
            // i = indice reel de l'ecran (numero affiche = i + 1) ; j = position
            // dans les vecteurs chemins/durees/etats, alignes sur ecrans_actifs.
            for (j, &i) in ecrans_actifs.iter().enumerate() {
                let e = etats
                    .get(j)
                    .copied()
                    .unwrap_or(etats_ligne_ecran(false, None));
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
                        // Ordre d'ajout RTL : +10, +1, -1, -10, ban,
                        // etoile, duree → visuel LTR duree, etoile,
                        // ban, -10, -1, +1, +10.
                        // Magnétoscope : un chevron = 1 min, deux = 10 min.
                        let unite = tr(app.interface.lang, TrKey::LabelUniteMinutes);
                        ui.add_enabled_ui(e.plus10, |ui| {
                            if bouton_seek(
                                ui,
                                Icon::ChevronsRight,
                                tr(app.interface.lang, TrKey::LabelPlus10m),
                                unite,
                            )
                            .clicked()
                            {
                                app.seek_video_on(i, 600);
                            }
                        });
                        ui.add_enabled_ui(e.plus1, |ui| {
                            if bouton_seek(
                                ui,
                                Icon::ChevronRight,
                                tr(app.interface.lang, TrKey::LabelPlus1m),
                                unite,
                            )
                            .clicked()
                            {
                                app.seek_video_on(i, 60);
                            }
                        });
                        ui.add_enabled_ui(e.moins1, |ui| {
                            if bouton_seek(
                                ui,
                                Icon::ChevronLeft,
                                tr(app.interface.lang, TrKey::LabelMoins1m),
                                unite,
                            )
                            .clicked()
                            {
                                app.seek_video_on(i, -60);
                            }
                        });
                        ui.add_enabled_ui(e.moins10, |ui| {
                            if bouton_seek(
                                ui,
                                Icon::ChevronsLeft,
                                tr(app.interface.lang, TrKey::LabelMoins10m),
                                unite,
                            )
                            .clicked()
                            {
                                app.seek_video_on(i, -600);
                            }
                        });
                        let deja_favori = courants
                            .get(i)
                            .is_some_and(|p| crate::favoris::est_favori(&app.state.favoris, p));
                        let deja_banni = courants
                            .get(i)
                            .is_some_and(|p| app.config.banned.contains(p));
                        let tip_fav = if deja_favori {
                            tr(app.interface.lang, TrKey::TrayActionFavoriRetirer)
                        } else {
                            tr(app.interface.lang, TrKey::TrayActionFavoriAjouter)
                        };
                        let tip_ban = if deja_banni {
                            tr(app.interface.lang, TrKey::BtnDebannir)
                        } else {
                            tr(app.interface.lang, TrKey::BtnBannir)
                        };
                        // Etoile toujours Star (contour par defaut). Doree
                        // si deja favori ; StarOff (barre) trop proche d'un
                        // glyphe "interdit".
                        let glyphe_fav = char::from(Icon::Star).to_string();
                        let texte_fav = if deja_favori {
                            egui::RichText::new(glyphe_fav).color(palette_ui(ui).lisible(FAVORI))
                        } else {
                            egui::RichText::new(glyphe_fav)
                        };
                        let glyphe_ban = char::from(Icon::Ban);
                        ui.add_enabled_ui(e.ban, |ui| {
                            if ui
                                .add(egui::Button::new(glyphe_ban.to_string()).small())
                                .on_hover_text(tip_ban)
                                .clicked()
                            {
                                app.basculer_ban_ecran(i);
                            }
                        });
                        ui.add_enabled_ui(e.favori, |ui| {
                            if ui
                                .add(egui::Button::new(texte_fav).small())
                                .on_hover_text(tip_fav)
                                .clicked()
                            {
                                app.basculer_favori_ecran(i);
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
                            .color(encre_faible(ui))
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

/// Seek compact : glyphe magnetoscope, duree complete au survol.
fn bouton_seek(ui: &mut egui::Ui, glyphe: Icon, libelle: &str, unite: &str) -> egui::Response {
    small_button_utility(ui, &char::from(glyphe).to_string())
        .on_hover_text(format!("{libelle} {unite}"))
}

/// Activation des six actions de la rangee ecran (favori, ban, quatre seeks).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct EtatsLigneEcran {
    pub favori: bool,
    pub ban: bool,
    pub moins10: bool,
    pub moins1: bool,
    pub plus1: bool,
    pub plus10: bool,
}

pub(crate) fn etats_ligne_ecran(
    a_un_fond: bool,
    video: Option<(u64, Option<u64>)>,
) -> EtatsLigneEcran {
    if !a_un_fond {
        return EtatsLigneEcran {
            favori: false,
            ban: false,
            moins10: false,
            moins1: false,
            plus1: false,
            plus10: false,
        };
    }
    let (moins10, moins1, plus1, plus10) = match video {
        None => (false, false, false, false),
        Some((pos, duree)) => (
            crate::video::recul_possible(pos),
            crate::video::recul_possible(pos),
            crate::video::seek_possible(pos, 60, duree),
            crate::video::seek_possible(pos, 600, duree),
        ),
    };
    EtatsLigneEcran {
        favori: true,
        ban: true,
        moins10,
        moins1,
        plus1,
        plus10,
    }
}

pub(crate) fn appliquer_verrou_stop(e: EtatsLigneEcran, en_noir: bool) -> EtatsLigneEcran {
    if !en_noir {
        return e;
    }
    EtatsLigneEcran {
        favori: false,
        ban: false,
        moins10: false,
        moins1: false,
        plus1: false,
        plus10: false,
    }
}

#[cfg(test)]
mod etats_ligne_ecran_tests {
    use super::{appliquer_verrou_stop, etats_ligne_ecran};

    #[test]
    fn sans_fond_tout_inactif() {
        let e = etats_ligne_ecran(false, None);
        assert!(!e.favori && !e.ban && !e.moins10 && !e.moins1 && !e.plus1 && !e.plus10);
    }

    #[test]
    fn image_favori_ban_actifs_seeks_inactifs() {
        let e = etats_ligne_ecran(true, None);
        assert!(e.favori && e.ban);
        assert!(!e.moins10 && !e.moins1 && !e.plus1 && !e.plus10);
    }

    #[test]
    fn video_en_cours_seeks_selon_bornes() {
        let debut = etats_ligne_ecran(true, Some((0, Some(3600))));
        assert!(debut.favori && debut.ban);
        assert!(!debut.moins1 && !debut.moins10);
        assert!(debut.plus1 && debut.plus10);

        let milieu = etats_ligne_ecran(true, Some((1200, Some(3600))));
        assert!(milieu.moins1 && milieu.moins10 && milieu.plus1 && milieu.plus10);

        let fin = etats_ligne_ecran(true, Some((3590, Some(3600))));
        assert!(fin.moins1 && fin.moins10);
        assert!(!fin.plus1 && !fin.plus10);
    }

    #[test]
    fn stop_arme_desactive_tout_le_puits() {
        let e = appliquer_verrou_stop(etats_ligne_ecran(true, Some((1200, Some(3600)))), true);
        assert!(!e.favori && !e.ban && !e.moins10 && !e.moins1 && !e.plus1 && !e.plus10);
        let libre = appliquer_verrou_stop(etats_ligne_ecran(true, None), false);
        assert!(libre.favori && libre.ban);
    }
}
