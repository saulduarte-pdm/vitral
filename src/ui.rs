use crate::config::MIN_INTERVAL_SECS;
use crate::ds::*;
use crate::i18n::{tr, TrKey};
use crate::{startup, App};

/// Textures bitmap stitch chargees une seule fois au premier rendu.
pub(crate) struct StitchTextures {
    /// Icone applicative 64x64 (vignette mode compact).
    pub app_icon: egui::TextureHandle,
    /// Icone "+1 min" 48x48 (bouton seek).
    pub plus1: egui::TextureHandle,
    /// Icone "+10 min" 48x48 (bouton seek).
    pub plus10: egui::TextureHandle,
    /// Icone fleches circulaires 32x32 (bouton Reinitialiser le cycle, maquette).
    pub reset: egui::TextureHandle,
    /// Drapeau France 24x16 (selecteur de langue).
    pub flag_fr: egui::TextureHandle,
    /// Drapeau Royaume-Uni 24x16 (selecteur de langue).
    pub flag_en: egui::TextureHandle,
}

impl App {
    // --- Actions metier extraites (une seule copie de chaque logique) ---

    /// Logique metier "Tout retirer" : efface dossiers + cache, persiste, rafraichit.
    /// Appelant responsable de gerer confirm_remove_all avant/apres.
    ///
    /// Depuis le lot 2 (docs/specs/2026-08-15-latence-demarrage-thread-ui.md),
    /// `refresh()` est asynchrone : le statut metier pose juste apres sera
    /// ecrase par le statut de rotation (`appliquer_refresh`) des que le
    /// resultat du scan de fond arrivera, quelques dizaines de ms plus tard.
    /// Comportement accepte : le statut "N dossier(s) retire(s)" ne fait donc
    /// que flasher brievement. Pas de contournement voulu.
    pub(crate) fn action_tout_retirer(&mut self) {
        let n = self.config.folders.len();
        self.config.folders.clear();
        self.folder_images.clear();
        self.persist();
        self.refresh();
        self.status = format!("{n}{}", tr(self.lang, TrKey::StatutDossiersRetiresSuffixe));
        self.confirm_remove_all = false;
    }

    /// Logique metier "Reinitialiser le cycle" : vide seen/unreadable, persiste,
    /// rafraichit.
    ///
    /// Meme remarque que `action_tout_retirer` : `refresh()` etant asynchrone
    /// depuis le lot 2, le statut pose ici sera ecrase par le statut de
    /// rotation a la reception du resultat. Voulu, pas de contournement.
    pub(crate) fn action_reset_cycle(&mut self) {
        self.seen.clear();
        self.folder_infos_dirty = true;
        self.unreadable.clear();
        self.persist_state();
        self.refresh();
        self.status = tr(self.lang, TrKey::StatutCycleReinitialise).into();
    }

    /// Applique l'etat courant de `launch_at_startup` au registre Windows et met a
    /// jour le statut ; resynchronise le drapeau sur le registre en cas d'erreur.
    pub(crate) fn apply_startup_setting(&mut self) {
        match startup::set_enabled(self.launch_at_startup) {
            Ok(()) => {
                self.status = if self.launch_at_startup {
                    tr(self.lang, TrKey::StatutDemarrageActive).into()
                } else {
                    tr(self.lang, TrKey::StatutDemarrageDesactive).into()
                };
            }
            Err(e) => {
                self.status = format!("{}{e}", tr(self.lang, TrKey::PrefixeErreurDemarrageAuto));
                // Resynchronise sur l'etat reel du registre.
                self.launch_at_startup = startup::is_enabled();
            }
        }
    }

    /// Cree les trois textures bitmap stitch UNE SEULE FOIS (a la premiere frame).
    /// Sans effet apres la premiere initialisation.
    pub(crate) fn ensure_stitch_textures(&mut self, ctx: &egui::Context) {
        if self.stitch_tex.is_some() {
            return;
        }
        let app_icon = ctx.load_texture(
            "stitch-app",
            egui::ColorImage::from_rgba_unmultiplied(
                [64, 64],
                include_bytes!("../assets/stitch/app-64.rgba"),
            ),
            egui::TextureOptions::LINEAR,
        );
        let plus1 = ctx.load_texture(
            "stitch-plus1",
            egui::ColorImage::from_rgba_unmultiplied(
                [48, 48],
                include_bytes!("../assets/stitch/plus1-48.rgba"),
            ),
            egui::TextureOptions::LINEAR,
        );
        let plus10 = ctx.load_texture(
            "stitch-plus10",
            egui::ColorImage::from_rgba_unmultiplied(
                [48, 48],
                include_bytes!("../assets/stitch/plus10-48.rgba"),
            ),
            egui::TextureOptions::LINEAR,
        );
        let reset = ctx.load_texture(
            "stitch-reset",
            egui::ColorImage::from_rgba_unmultiplied(
                [32, 32],
                include_bytes!("../assets/stitch/reset-32.rgba"),
            ),
            egui::TextureOptions::LINEAR,
        );
        let flag_fr = ctx.load_texture(
            "stitch-flag-fr",
            egui::ColorImage::from_rgba_unmultiplied(
                [24, 16],
                include_bytes!("../assets/stitch/flag-fr-24.rgba"),
            ),
            egui::TextureOptions::LINEAR,
        );
        let flag_en = ctx.load_texture(
            "stitch-flag-en",
            egui::ColorImage::from_rgba_unmultiplied(
                [24, 16],
                include_bytes!("../assets/stitch/flag-en-24.rgba"),
            ),
            egui::TextureOptions::LINEAR,
        );
        self.stitch_tex = Some(StitchTextures {
            app_icon,
            plus1,
            plus10,
            reset,
            flag_fr,
            flag_en,
        });
    }

    /// Selecteur de langue : bouton montrant UNIQUEMENT le drapeau de la langue
    /// courante (pas de code replie). Geometrie imposee par l'appelant (largeur,
    /// hauteur, taille du drapeau) pour s'aligner sur la rangee qui le contient :
    /// 40 x h_btn / drapeau 24x16 en compact, 48x48 / drapeau 36x24 en etendu
    /// (meme encombrement visuel que l'icone applicative). Au clic, ouvre un
    /// popup listant les drapeaux seuls (sans code) pour les deux langues.
    /// Repli texte "FR"/"EN" (meme geometrie) si les textures stitch ne sont pas
    /// encore chargees. Au changement : langue effective mise a jour,
    /// config.language = Some(..), sauvegarde immediate ; egui se redessine a la
    /// frame suivante et le tray est resynchronise par update() (lot 5).
    pub(crate) fn ui_selecteur_langue(
        &mut self,
        ui: &mut egui::Ui,
        largeur: f32,
        hauteur: f32,
        drapeau: egui::Vec2,
    ) {
        let icon_courant = self
            .stitch_tex
            .as_ref()
            .map(|t| match self.lang {
                crate::i18n::Lang::Fr => t.flag_fr.id(),
                crate::i18n::Lang::En => t.flag_en.id(),
            })
            .map(|id| egui::load::SizedTexture::new(id, drapeau));
        let code_courant = match self.lang {
            crate::i18n::Lang::Fr => "FR",
            crate::i18n::Lang::En => "EN",
        };
        // Repli texte si pas de drapeau charge : sinon le bouton serait vide.
        let texte_bouton = if icon_courant.is_some() {
            ""
        } else {
            code_courant
        };
        let bouton =
            button_icon_text_centered(ui, largeur, hauteur, icon_courant, None, texte_bouton, true);
        let popup_id = ui.make_persistent_id("selecteur-langue-popup");
        if bouton.clicked() {
            ui.memory_mut(|mem| mem.toggle_popup(popup_id));
        }
        let avant = self.lang;
        egui::popup::popup_below_widget(
            ui,
            popup_id,
            &bouton,
            egui::popup::PopupCloseBehavior::CloseOnClickOutside,
            |ui| {
                ui.set_min_width(largeur);
                for (lang, code, tex) in [
                    (
                        crate::i18n::Lang::Fr,
                        "FR",
                        self.stitch_tex.as_ref().map(|t| t.flag_fr.id()),
                    ),
                    (
                        crate::i18n::Lang::En,
                        "EN",
                        self.stitch_tex.as_ref().map(|t| t.flag_en.id()),
                    ),
                ] {
                    // Entree drapeau seul, cliquable ; repli texte (code) si la
                    // texture n'est pas chargee.
                    let clic = match tex {
                        Some(id) => {
                            let img = egui::load::SizedTexture::new(id, egui::vec2(24.0, 16.0));
                            ui.add(egui::ImageButton::new(img)).clicked()
                        }
                        None => ui.selectable_value(&mut self.lang, lang, code).clicked(),
                    };
                    if clic {
                        self.lang = lang;
                        ui.memory_mut(|mem| mem.close_popup());
                    }
                }
            },
        );
        if self.lang != avant {
            self.config.language = Some(self.lang);
            self.persist();
        }
    }

    /// Actions mode compact : deux boutons neutres sombres cote a cote pleine
    /// largeur (Quitter / Reinitialiser le cycle). Le bouton Quitter remplace
    /// l'ancien "Tout retirer" (demande utilisateur) : action immediate, sans
    /// confirmation, meme logique que le menu tray (App::action_quitter).
    pub(crate) fn ui_actions_destructives_compact(&mut self, ui: &mut egui::Ui) {
        let w = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0;
        // Icone bitmap de la maquette (fleches circulaires), avec repli sur le
        // glyphe Lucide si la texture n'est pas chargee.
        let tex_reset = self
            .stitch_tex
            .as_ref()
            .map(|t| egui::load::SizedTexture::new(t.reset.id(), egui::vec2(18.0, 18.0)));
        ui.horizontal(|ui| {
            // Bouton a contenu centre peint a la main (image_and_text d'egui
            // peint toujours a gauche, cf. button_icon_text_centered).
            let ctx = ui.ctx().clone();
            // Glyphe LogOut en rouge (COLOR_ERROR), texte dans la couleur du
            // theme : signale l'action de sortie sans en faire un bouton danger.
            if button_icon_text_centered(
                ui,
                w,
                BTN_H_MD,
                None,
                Some((char::from(Icon::LogOut), COLOR_ERROR)),
                tr(self.lang, TrKey::BtnQuitter),
                true,
            )
            .clicked()
            {
                self.action_quitter(&ctx, "quit-bouton");
            }
            if button_icon_text_centered(
                ui,
                w,
                BTN_H_MD,
                tex_reset,
                None,
                tr(self.lang, TrKey::BtnReinitialiserCycle),
                true,
            )
            .clicked()
            {
                self.action_reset_cycle();
            }
        });
    }

    /// Largeur du champ d'edition de l'intervalle, ajustee au nombre de
    /// chiffres saisis (mesure galley), avec un minimum pour rester cliquable
    /// a 1-2 chiffres. Partagee entre la carte de statut (vue etendue) et la
    /// ligne compacte Parametres / intervalle / demarrage.
    pub(crate) fn largeur_champ_intervalle(&self, ui: &egui::Ui) -> f32 {
        let g = ui.fonts(|f| {
            f.layout_no_wrap(
                self.interval_input.clone(),
                egui::FontId::proportional(STAT_TEXT_SIZE),
                egui::Color32::WHITE,
            )
        });
        (g.size().x + 10.0).max(28.0)
    }

    /// Champ d'edition de l'intervalle (largeur `field_w`), valide et persiste
    /// a la perte de focus. Marge verticale nulle : la boite colle au texte,
    /// donc le bas de l'ecriture s'aligne sur les textes voisins.
    pub(crate) fn ui_champ_intervalle(&mut self, ui: &mut egui::Ui, field_w: f32) {
        let resp = ui.add(
            egui::TextEdit::singleline(&mut self.interval_input)
                .desired_width(field_w)
                .font(egui::FontId::proportional(STAT_TEXT_SIZE))
                .margin(egui::Margin::symmetric(5.0, 0.0))
                .horizontal_align(egui::Align::Center),
        );
        if resp.lost_focus() {
            if let Ok(v) = self.interval_input.parse::<u64>() {
                self.config.interval_secs = v.max(MIN_INTERVAL_SECS);
            }
            // Resynchronise toujours le champ sur la valeur reelle.
            self.interval_input = self.config.interval_secs.to_string();
            self.persist();
        }
    }
}
