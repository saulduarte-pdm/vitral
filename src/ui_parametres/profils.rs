//! Carte Profils de la page Parametres.
//!
//! ComboBox du profil actif, case du profil virtuel "Favoris", champ de nom et
//! les trois actions (Nouveau / Renommer / Supprimer) avec leurs
//! post-traitements. Extrait de `ui_parametres.rs` sans changement de
//! comportement : meme ordre d'emission des widgets, memes mutations.

use crate::app_media;
use crate::ds::*;
use crate::historique;
use crate::i18n::{tr, TrKey};
use crate::profil;
use crate::App;

/// Largeur du selecteur de profil : assez pour un libelle courant sans
/// s'etirer avec le nom le plus long de la liste.
const PROFIL_COMBO_W: f32 = 140.0;
/// Largeur plancher du champ de nom, une fois les boutons servis a droite.
const PROFIL_NOM_MIN_W: f32 = 120.0;
/// Marge horizontale des trois actions : plus courte que le `button_padding`
/// du theme (12), pour que « Supprimer » tienne dans la largeur de la fenetre.
const PROFIL_BOUTON_PAD_X: f32 = 6.0;
/// Ecart entre les trois actions, plus court que l'`item_spacing` du theme.
const PROFIL_BOUTON_GAP: f32 = 4.0;

/// Pose la carte Profils dans `ui`. Le separateur de section qui la precede
/// reste a la charge du parent.
pub(in crate::ui_parametres) fn poser(app: &mut App, ui: &mut egui::Ui) {
    // Bande titree PROFIL de la maquette : le titre mono capitale remplace le
    // libelle inline, qui ne pouvait pas se centrer proprement sur la hauteur
    // de la ComboBox.
    bande_section(ui, tr(app.interface.lang, TrKey::TitreBandeProfil), |ui| {
        let profil_actif_nom = app.config.profil_actif.clone();
        let profil_actif_libelle = app
            .config
            .profils
            .iter()
            .find(|p| p.nom == profil_actif_nom)
            .map(|p| profil::libelle(p, app.interface.lang))
            .unwrap_or_default();
        // Contrainte d'emprunt egui : impossible d'iterer
        // &app.config.profils et d'appeler &mut app dans la
        // meme closure (meme motif que la ComboBox de tri,
        // ui_central.rs) : on collecte d'abord les donnees
        // (nom brut, libelle), on note l'action voulue dans
        // une variable locale, on l'execute APRES la closure.
        let profils_choix: Vec<(String, String)> = app
            .config
            .profils
            .iter()
            .map(|p| (p.nom.clone(), profil::libelle(p, app.interface.lang)))
            .collect();
        let mut bascule_vers: Option<String> = None;
        // Case a cocher du profil virtuel "Favoris" (lot 4c-c
        // chantier profils) : superpose au profil reel sans
        // le remplacer dans l'interface (App::basculer_favoris
        // ne touche ni config.folders ni profil_nom_input).
        // Meme motif d'emprunt que le reste de la carte :
        // action notee en locale, executee apres la closure.
        let mut action_favoris: Option<bool> = None;
        let mut action_hors: Option<bool> = None;
        let mut action_nouveau = false;
        let mut action_renommer = false;
        let mut action_supprimer = false;

        // UNE seule rangee : selecteur, case Favoris et champ de nom a
        // gauche, les trois actions ancrees a DROITE. La disposition
        // precedente (trois rangees, tout cale a gauche) laissait la moitie
        // droite de la bande vide et poussait les boutons trois lignes plus
        // bas que le selecteur auquel ils se rapportent.
        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt("profil_actif_combo")
                .width(PROFIL_COMBO_W)
                .selected_text(profil_actif_libelle)
                .show_ui(ui, |ui| {
                    for (nom, libelle) in &profils_choix {
                        let selectionne = *nom == profil_actif_nom;
                        if ui.selectable_label(selectionne, libelle.as_str()).clicked()
                            && !selectionne
                        {
                            bascule_vers = Some(nom.clone());
                        }
                    }
                });
            {
                let mut favoris_actif = app.config.favoris_actif;
                if setting_checkbox(
                    ui,
                    &mut favoris_actif,
                    tr(app.interface.lang, TrKey::LibJouerFavoris),
                ) {
                    action_favoris = Some(favoris_actif);
                }
            }
            {
                let mut hors = app.config.hors_favoris_actif;
                if setting_checkbox(ui, &mut hors, tr(app.interface.lang, TrKey::LibHorsFavoris)) {
                    action_hors = Some(hors);
                }
            }
            // Tout en left_to_right, avec la largeur du champ CALCULEE : un
            // sous-layout `right_to_left` reclamait toute la largeur restante
            // et poussait la page au-dela du bord de la fenetre (colonnes
            // tronquees, boutons hors champ).
            let l_nouveau = tr(app.interface.lang, TrKey::BtnProfilNouveau);
            let l_renommer = tr(app.interface.lang, TrKey::BtnProfilRenommer);
            let l_supprimer = tr(app.interface.lang, TrKey::BtnProfilSupprimer);
            // Padding et ecart locaux : le theme (12 px) poussait « Supprimer »
            // hors du bord droit. On restaure ensuite pour le reste de la page.
            let pad_theme = ui.spacing().button_padding;
            let gap_theme = ui.spacing().item_spacing.x;
            ui.spacing_mut().button_padding.x = PROFIL_BOUTON_PAD_X;
            let w_boutons = largeur_bouton_action(ui, l_nouveau)
                + largeur_bouton_action(ui, l_renommer)
                + largeur_bouton_action(ui, l_supprimer)
                + 3.0 * PROFIL_BOUTON_GAP;
            let w_champ = (ui.available_width() - w_boutons).max(PROFIL_NOM_MIN_W);
            ui.add(
                egui::TextEdit::singleline(&mut app.profils_state.profil_nom_input)
                    .hint_text(tr(app.interface.lang, TrKey::LabelNomProfil))
                    .desired_width(w_champ),
            );
            ui.spacing_mut().item_spacing.x = PROFIL_BOUTON_GAP;
            if bouton_action(ui, l_nouveau, false).clicked() {
                action_nouveau = true;
            }
            if bouton_action(ui, l_renommer, false).clicked() {
                action_renommer = true;
            }
            if bouton_action(ui, l_supprimer, true).clicked() {
                action_supprimer = true;
            }
            ui.spacing_mut().button_padding = pad_theme;
            ui.spacing_mut().item_spacing.x = gap_theme;
        });

        if let Some(nom) = bascule_vers {
            app.basculer_profil(&nom);
        }
        if let Some(actif) = action_favoris {
            app.basculer_favoris(actif);
        }
        if let Some(actif) = action_hors {
            app.basculer_hors_favoris(actif);
        }
        if action_nouveau {
            let trimme = app.profils_state.profil_nom_input.trim().to_string();
            let defaut = tr(app.interface.lang, TrKey::ProfilNouveauNomParDefaut).to_string();
            let nom_souhaite = if trimme.is_empty() { &defaut } else { &trimme };
            // Un profil cree HERITE des dossiers courants. Le
            // partir vide faisait basculer sur une playlist vide
            // sans rien dire a l'utilisateur : le bouton Demarrer
            // paraissait mort (diagnostic du 2026-08-16).
            let herites = app.config.folders.clone();
            let nom_retenu = profil::creer(&mut app.config, nom_souhaite, herites);
            // La creation bascule aussitot sur le nouveau profil :
            // meme post-traitement que toute autre bascule, donc
            // meme point d'entree.
            app.basculer_profil(&nom_retenu);
        }
        if action_renommer {
            let actif = app.config.profil_actif.clone();
            if let Ok(nom_retenu) =
                profil::renommer(&mut app.config, &actif, &app.profils_state.profil_nom_input)
            {
                // Fait suivre l'historique du profil renomme
                // sous son nouveau nom (identification par
                // nom, voir src/historique.rs). `nom_retenu`
                // est le nom REELLEMENT retenu par
                // `profil::renommer` (peut differer du nom
                // demande, voir `profil::nom_unique`) : c'est
                // celui-la, pas `app.profils_state.profil_nom_input`, qui
                // doit servir de nouvelle cle.
                historique::renommer(&mut app.state.historiques, &actif, &nom_retenu);
                app.profils_state.profil_nom_input = nom_retenu;
                app.persist();
                app.persist_state();
            }
        }
        if action_supprimer {
            let actif = app.config.profil_actif.clone();
            match profil::supprimer(&mut app.config, &actif) {
                Err(profil::ErreurProfil::DernierProfil) => {
                    app.interface.status.poser(
                        tr(app.interface.lang, TrKey::StatutProfilDernier),
                        crate::app_interface::NiveauStatut::Avertissement,
                    );
                }
                Ok(()) => {
                    // `profil::supprimer` a deja bascule
                    // `config.profil_actif` sur le profil de
                    // repli (et recopie ses dossiers) : pas de
                    // second appel a `basculer_profil` ici
                    // (double bascule), seulement le meme
                    // ajustement d'historique que
                    // `App::changer_source_historique` --
                    // retirer l'entree du profil supprime
                    // (relevee AVANT l'appel a
                    // `profil::supprimer`, via `actif`) puis
                    // charger celui du profil de repli, deja
                    // actif dans `app.config`.
                    historique::supprimer(&mut app.state.historiques, &actif);
                    app.historique_state.historique = historique::lire(
                        &app.state.historiques,
                        &historique::cle_courante(
                            &app.config.profil_actif,
                            app.config.favoris_actif,
                        ),
                        app.media.monitor_count as usize,
                        app_media::HISTORIQUE_MAX,
                    );
                    app.media.folder_images.clear();
                    app.profils_state.profil_nom_input = app.config.profil_actif.clone();
                    app.persist();
                    app.persist_state();
                    app.media.folder_infos_dirty = true;
                    app.refresh();
                }
                Err(profil::ErreurProfil::Inconnu) => {}
            }
        }
    });
}
