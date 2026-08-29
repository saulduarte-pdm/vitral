//! Page Parametres de l'interface (`App::ui_page_parametres`).
//!
//! Remplace les panneaux habituels (panneau du bas + panneau central) quand
//! `self.interface.show_settings` est vrai : bouton Retour, carte Theme, cases a
//! cocher, ecrans, raccourcis clavier, bannissements. Extrait de ui.rs sans
//! changement de comportement.
//!
//! Les deux cartes les plus volumineuses vivent dans des sous-modules dedies
//! (meme motif que `src/app_update/`) : la carte Profils (`profils`) et la
//! carte Raccourcis (`raccourcis`). Le parent garde l'ossature de la page --
//! CentralPanel, ScrollArea, bouton Retour -- et les separateurs de section,
//! pour que l'ordre des cartes reste lisible ici.

mod favoris;
mod jetons;
mod profils;
mod raccourcis;
mod systeme;
mod theme;

use crate::ds::*;
use crate::folders::ordre_bans;
use crate::i18n::{tr, TrKey};
use crate::{shellops, App};

/// Hauteur de la liste des bannissements : tout l'espace restant sous la
/// bande, moins la respiration du bas, sans jamais descendre sous le plancher
/// historique `SCROLL_BAN_H` (fenetre courte, ou page deja remplie).
fn hauteur_liste_bannis(dispo: f32) -> f32 {
    (dispo - 8.0).max(SCROLL_BAN_H)
}

impl App {
    /// Affiche la page Parametres, en remplacement des panneaux habituels
    /// (panneau du bas + panneau central) quand `self.interface.show_settings` est vrai.
    /// Un unique CentralPanel avec ScrollArea verticale, de haut en bas :
    /// bouton Retour, carte Theme, quatre cases a cocher, liste Raccourcis,
    /// liste Bannissements. Logique interne inchangee (deplacee depuis
    /// ui_panneau_bas, pas dupliquee).
    pub(crate) fn ui_page_parametres(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    // Bouton Retour : meme gabarit que Parametres, texte agrandi
                    // comme les autres boutons pleine largeur. En mode COMPACT il
                    // partage la ligne avec un bouton "Vue étendue" (point 14c) :
                    // raccourci direct vers la vue etendue sans repasser par le
                    // compact (meme bascule que "Afficher les dossiers").
                    if self.config.compact {
                        let w = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0;
                        ui.horizontal(|ui| {
                            if button_neutral_sized(
                                ui,
                                egui::RichText::new(icon_label(
                                    Icon::ArrowLeft,
                                    tr(self.interface.lang, TrKey::BtnRetour),
                                ))
                                .size(FONT_BUTTON),
                                w,
                                BTN_H_MD,
                            )
                            .clicked()
                            {
                                self.interface.show_settings = false;
                            }
                            // Reste sur la page Parametres (retour utilisateur) :
                            // seule la fenetre bascule en gabarit etendu, Retour
                            // ramenera ensuite a la vue etendue.
                            if button_neutral_sized(
                                ui,
                                egui::RichText::new(tr(self.interface.lang, TrKey::BtnVueEtendue))
                                    .size(FONT_BUTTON),
                                w,
                                BTN_H_MD,
                            )
                            .clicked()
                            {
                                self.action_basculer_vue(false);
                            }
                        });
                    } else if button_neutral_sized(
                        ui,
                        egui::RichText::new(icon_label(
                            Icon::ArrowLeft,
                            tr(self.interface.lang, TrKey::BtnRetour),
                        ))
                        .size(FONT_BUTTON),
                        ui.available_width(),
                        BTN_H_MD,
                    )
                    .clicked()
                    {
                        self.interface.show_settings = false;
                    }

                    // Bande THÈME : rangée unique (pistes + aperçu des
                    // couleurs), rendue et appliquée par son propre module.
                    section_separator(ui);
                    let sys_dark = ctx.style().visuals.dark_mode;
                    let choix = theme::poser(self, ui);
                    theme::appliquer(self, choix, sys_dark);
                    if self.interface.jetons_ouverts {
                        section_separator(ui);
                        jetons::poser(self, ui);
                    }

                    // Carte Profils : ComboBox du profil actif + gestion
                    // (Nouveau / Renommer / Supprimer). config.folders reste
                    // la source de verite lue par le pipeline ; changer de
                    // profil recopie ses dossiers dedans (profil::basculer),
                    // editer les dossiers recopie vers le profil actif
                    // (profil::synchroniser_actif, deja cable aux trois
                    // points d'ecriture de config.folders).
                    section_separator(ui);
                    profils::poser(self, ui);

                    section_separator(ui);
                    favoris::poser(self, ui);

                    // Cases a cocher systeme, dans la bande titree SYSTÈME de
                    // la maquette (titre mono capitale au-dessus du cadre).
                    section_separator(ui);
                    systeme::poser(self, ui);

                    // Ecrans : une case a cocher par ecran compte par le shell,
                    // pour exclure manuellement un ecran allume mais eteint
                    // physiquement (non detectable par les API Windows).
                    section_separator(ui);
                    bande_section(ui, tr(self.interface.lang, TrKey::TitreEcrans), |ui| {
                        let n = self.media.monitor_count as usize;
                        let mut a_persister = false;
                        let mut ecran_desactive: Option<usize> = None;
                        let mut pin_change = false;
                        ui.columns(2, |colonnes| {
                            colonnes[0].vertical(|ui| {
                                for i in 0..n {
                                    let actuellement_utilise =
                                        !self.config.disabled_screens.contains(&i);
                                    let nb_actifs = (0..n)
                                        .filter(|j| !self.config.disabled_screens.contains(j))
                                        .count();
                                    let derniere_case = actuellement_utilise && nb_actifs <= 1;
                                    let mut utilise = actuellement_utilise;
                                    ui.add_enabled_ui(!derniere_case, |ui| {
                                        if setting_checkbox(
                                            ui,
                                            &mut utilise,
                                            &format!(
                                                "{} {}",
                                                tr(
                                                    self.interface.lang,
                                                    TrKey::ChkUtiliserEcranPrefixe
                                                ),
                                                i + 1
                                            ),
                                        ) {
                                            if utilise {
                                                self.config.disabled_screens.retain(|&x| x != i);
                                            } else {
                                                self.config.disabled_screens.push(i);
                                                ecran_desactive = Some(i);
                                            }
                                            a_persister = true;
                                        }
                                    });
                                }
                            });
                            colonnes[1].vertical(|ui| {
                                let tray = crate::window::work_area_rect_tray();
                                let ecran_tray = (0..n).find(|&i| {
                                    crate::wallpaper::monitor_rect(&self.media.dw, i as u32)
                                        .ok()
                                        .map(crate::window::work_area_rect_pour_moniteur)
                                        .is_some_and(|z| crate::window::meme_ecran(z, tray))
                                });
                                for i in 0..n {
                                    if !crate::window::doit_proposer_pin(i, ecran_tray) {
                                        continue;
                                    }
                                    let mut fixer = self.config.ecran_fenetre == Some(i);
                                    if setting_checkbox(
                                        ui,
                                        &mut fixer,
                                        &format!(
                                            "{} {}",
                                            tr(
                                                self.interface.lang,
                                                TrKey::ChkFixerFenetreEcranPrefixe
                                            ),
                                            i + 1
                                        ),
                                    ) {
                                        self.config.ecran_fenetre =
                                            crate::window::bascule_ecran_fenetre(
                                                self.config.ecran_fenetre,
                                                i,
                                                fixer,
                                            );
                                        pin_change = true;
                                        a_persister = true;
                                    }
                                }
                            });
                        });
                        if pin_change {
                            self.interface.wants_tray_anchor = true;
                            self.interface.tray_anchor_frames = 0;
                            self.interface.wants_clamp = false;
                            self.interface.clamp_anchor_br = None;
                            self.interface.last_auto_size = None;
                        }
                        if a_persister {
                            self.persist();
                        }
                        if let Some(i) = ecran_desactive {
                            self.kill_video_on_screen(i);
                        }
                    });

                    // Raccourcis : contenu de l'ancien accordeon, en carte pour
                    // delimiter la zone.
                    section_separator(ui);
                    raccourcis::poser(self, ui);

                    // Bannissements : contenu de l'ancien accordeon, en carte
                    // pour delimiter la zone.
                    section_separator(ui);
                    let n_ban = self.config.banned.len();
                    let titre_ban = tr(self.interface.lang, TrKey::TitreBannissements);
                    let ban_header = if n_ban == 0 {
                        titre_ban.to_string()
                    } else {
                        format!("{titre_ban} ({n_ban})")
                    };
                    let mut to_unban: Option<usize> = None;
                    let mut to_recycle: Option<usize> = None;
                    bande_section(ui, &ban_header, |ui| {
                        if self.config.banned.is_empty() {
                            ui.label(tr(self.interface.lang, TrKey::LabelAucuneImageBannie));
                        } else {
                            let ordre = ordre_bans(&self.config.banned);
                            // Derniere bande de la page : elle descend jusqu'en
                            // bas de la zone visible plutot que de s'arreter a
                            // 91 px en laissant du vide sous elle.
                            let h = hauteur_liste_bannis(ui.available_height());
                            bounded_scroll(ui, "ban_scroll", h, |ui| {
                                for &idx_reel in &ordre {
                                    let path = &self.config.banned[idx_reel];
                                    let full = path.display().to_string();
                                    ui.horizontal(|ui| {
                                        // Layout droite-a-gauche : boutons ancres a droite,
                                        // libelle prend la largeur restante.
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                // Maquette : seule l'action de
                                                // suppression porte l'encre
                                                // saumon ; Débannir et Ouvrir
                                                // restent neutres.
                                                if bouton_action(
                                                    ui,
                                                    tr(self.interface.lang, TrKey::BtnSupprimer),
                                                    true,
                                                )
                                                .clicked()
                                                {
                                                    to_recycle = Some(idx_reel);
                                                }
                                                if bouton_action(
                                                    ui,
                                                    tr(self.interface.lang, TrKey::BtnDebannir),
                                                    false,
                                                )
                                                .clicked()
                                                {
                                                    to_unban = Some(idx_reel);
                                                }
                                                if bouton_action(
                                                    ui,
                                                    tr(self.interface.lang, TrKey::BtnOuvrir),
                                                    false,
                                                )
                                                .clicked()
                                                {
                                                    shellops::open_in_viewer(path);
                                                }
                                                label_elide_px(ui, &full, &full);
                                            },
                                        );
                                    });
                                }
                            });
                        }
                    });
                    if let Some(i) = to_unban {
                        self.config.banned.remove(i);
                        self.persist();
                        self.refresh();
                    }
                    if let Some(i) = to_recycle {
                        let path = self.config.banned[i].clone();
                        match shellops::recycle(&path) {
                            Ok(()) => {
                                self.config.banned.remove(i);
                                self.persist();
                                self.refresh();
                            }
                            Err(e) => {
                                self.interface.status = format!(
                                    "{}{e}",
                                    tr(self.interface.lang, TrKey::PrefixeErreurCorbeille)
                                )
                            }
                        }
                    }
                });
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hauteur_liste_bannis_prend_le_reste_sans_passer_sous_le_plancher() {
        assert_eq!(hauteur_liste_bannis(400.0), 392.0);
        // Fenetre courte : on garde le plancher plutot qu'une liste d'une ligne.
        assert_eq!(hauteur_liste_bannis(98.0), SCROLL_BAN_H);
        assert_eq!(hauteur_liste_bannis(0.0), SCROLL_BAN_H);
        assert_eq!(hauteur_liste_bannis(-50.0), SCROLL_BAN_H);
    }
}
