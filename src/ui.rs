use crate::config::MIN_INTERVAL_SECS;
use crate::ds::*;
use crate::i18n::{tr, TrKey};
use crate::{startup, App};

/// Textures bitmap stitch chargees une seule fois au premier rendu.
pub(crate) struct StitchTextures {
    /// Icone applicative 64x64 (vignette mode compact).
    pub app_icon: egui::TextureHandle,
    /// Icone "+1 min" 48x48 (bouton seek). Plus consommee par un ecran depuis
    /// la Phase 8 (quota d'icones, boutons +1/+10 passes en texte seul) ;
    /// chargee mais reservee au cas ou un ecran y reviendrait.
    #[allow(dead_code)]
    pub plus1: egui::TextureHandle,
    /// Icone "+10 min" 48x48 (bouton seek). Meme statut que `plus1` ci-dessus.
    #[allow(dead_code)]
    pub plus10: egui::TextureHandle,
    /// Icone fleches circulaires 32x32 (bouton Reinitialiser le cycle,
    /// maquette). Plus consommee depuis la Phase 8 (quota d'icones) ; chargee
    /// mais reservee au cas ou un ecran y reviendrait.
    #[allow(dead_code)]
    pub reset: egui::TextureHandle,
    /// Drapeaux 24x16 (selecteur de langue), indexes par langue. Ordre non
    /// signifiant (voir `Lang::TOUTES` pour l'ordre d'affichage).
    pub flags: Vec<(crate::i18n::Lang, egui::TextureHandle)>,
}

impl StitchTextures {
    /// Texture du drapeau de `lang`, si elle a ete chargee.
    pub(crate) fn flag(&self, lang: crate::i18n::Lang) -> Option<egui::TextureId> {
        self.flags
            .iter()
            .find(|(l, _)| *l == lang)
            .map(|(_, tex)| tex.id())
    }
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
        self.media.folder_images.clear();
        crate::profil::synchroniser_actif(&mut self.config);
        self.persist();
        self.refresh();
        self.interface.status = format!(
            "{n}{}",
            tr(self.interface.lang, TrKey::StatutDossiersRetiresSuffixe)
        );
        self.interface.confirm_remove_all = false;
    }

    /// Logique metier "Reinitialiser le cycle" : vide seen/unreadable, persiste,
    /// rafraichit.
    ///
    /// Meme remarque que `action_tout_retirer` : `refresh()` etant asynchrone
    /// depuis le lot 2, le statut pose ici sera ecrase par le statut de
    /// rotation a la reception du resultat. Voulu, pas de contournement.
    pub(crate) fn action_reset_cycle(&mut self) {
        self.media.seen.clear();
        self.media.folder_infos_dirty = true;
        self.media.unreadable.clear();
        self.persist_state();
        self.refresh();
        self.interface.status = tr(self.interface.lang, TrKey::StatutCycleReinitialise).into();
    }

    /// Applique l'etat courant de `launch_at_startup` au registre Windows et met a
    /// jour le statut ; resynchronise le drapeau sur le registre en cas d'erreur.
    pub(crate) fn apply_startup_setting(&mut self) {
        match startup::set_enabled(self.interface.launch_at_startup) {
            Ok(()) => {
                self.interface.status = if self.interface.launch_at_startup {
                    tr(self.interface.lang, TrKey::StatutDemarrageActive).into()
                } else {
                    tr(self.interface.lang, TrKey::StatutDemarrageDesactive).into()
                };
            }
            Err(e) => {
                self.interface.status = format!(
                    "{}{e}",
                    tr(self.interface.lang, TrKey::PrefixeErreurDemarrageAuto)
                );
                // Resynchronise sur l'etat reel du registre.
                self.interface.launch_at_startup = startup::is_enabled();
            }
        }
    }

    /// Cree les trois textures bitmap stitch UNE SEULE FOIS (a la premiere frame).
    /// Sans effet apres la premiere initialisation.
    pub(crate) fn ensure_stitch_textures(&mut self, ctx: &egui::Context) {
        if self.interface.stitch_tex.is_some() {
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
        // Table statique locale : chaque langue et ses octets de drapeau.
        // `include_bytes!` exige un chemin litteral, donc chaque entree est
        // ecrite explicitement ; ajouter une langue se resume a rallonger
        // cette table.
        let table_drapeaux: [(crate::i18n::Lang, &[u8]); 6] = [
            (
                crate::i18n::Lang::Fr,
                include_bytes!("../assets/stitch/flag-fr-24.rgba"),
            ),
            (
                crate::i18n::Lang::En,
                include_bytes!("../assets/stitch/flag-en-24.rgba"),
            ),
            (
                crate::i18n::Lang::Pt,
                include_bytes!("../assets/stitch/flag-pt-24.rgba"),
            ),
            (
                crate::i18n::Lang::Es,
                include_bytes!("../assets/stitch/flag-es-24.rgba"),
            ),
            (
                crate::i18n::Lang::Hi,
                include_bytes!("../assets/stitch/flag-hi-24.rgba"),
            ),
            (
                crate::i18n::Lang::Zh,
                include_bytes!("../assets/stitch/flag-zh-24.rgba"),
            ),
        ];
        let flags = table_drapeaux
            .into_iter()
            .map(|(lang, octets)| {
                // Nom derive du code de langue ("stitch-flag-fr", "stitch-flag-en") :
                // pas de table de noms a completer a chaque langue ajoutee.
                let tex = ctx.load_texture(
                    format!("stitch-flag-{}", lang.code().to_lowercase()),
                    egui::ColorImage::from_rgba_unmultiplied([24, 16], octets),
                    egui::TextureOptions::LINEAR,
                );
                (lang, tex)
            })
            .collect();
        self.interface.stitch_tex = Some(StitchTextures {
            app_icon,
            plus1,
            plus10,
            reset,
            flags,
        });
    }

    /// Selecteur de langue : bouton montrant UNIQUEMENT le drapeau de la langue
    /// courante (pas de code replie). Geometrie imposee par l'appelant (largeur,
    /// hauteur, taille du drapeau) pour s'aligner sur la rangee qui le contient :
    /// 40 x h_btn / drapeau 24x16 en compact, 48x48 / drapeau 36x24 en etendu
    /// (meme encombrement visuel que l'icone applicative). Au clic, ouvre un
    /// popup listant le drapeau SEUL de chaque langue de `Lang::TOUTES`, dans
    /// des cases serrees ; repli texte (code seul) via `selectable_value` si la
    /// texture correspondante n'est pas chargee.
    /// Repli texte "FR"/"EN" (meme geometrie) sur le bouton principal si les
    /// textures stitch ne sont pas encore chargees. Au changement : langue
    /// effective mise a jour, config.language = Some(..), sauvegarde immediate ;
    /// egui se redessine a la frame suivante et le tray est resynchronise par
    /// update() (lot 5).
    pub(crate) fn ui_selecteur_langue(
        &mut self,
        ui: &mut egui::Ui,
        largeur: f32,
        hauteur: f32,
        drapeau: egui::Vec2,
    ) {
        let icon_courant = self
            .interface
            .stitch_tex
            .as_ref()
            .and_then(|t| t.flag(self.interface.lang))
            .map(|id| egui::load::SizedTexture::new(id, drapeau));
        // Repli texte si pas de drapeau charge : sinon le bouton serait vide.
        let texte_bouton = if icon_courant.is_some() {
            ""
        } else {
            self.interface.lang.code()
        };
        let bouton =
            button_icon_text_centered(ui, largeur, hauteur, icon_courant, None, texte_bouton, true);
        let popup_id = ui.make_persistent_id("selecteur-langue-popup");
        if bouton.clicked() {
            ui.memory_mut(|mem| mem.toggle_popup(popup_id));
        }
        let avant = self.interface.lang;
        egui::popup::popup_below_widget(
            ui,
            popup_id,
            &bouton,
            egui::popup::PopupCloseBehavior::CloseOnClickOutside,
            |ui| {
                // Cases serrees autour du drapeau : le code de langue a cote
                // doublait la largeur utile et, la largeur du popup etant celle
                // du bouton, il se retrouvait coupe sur deux lignes ("F" / "R").
                // Le drapeau seul identifie la langue ; le code ne sert plus que
                // de repli quand la texture n'est pas chargee.
                ui.spacing_mut().button_padding = egui::vec2(2.0, 2.0);
                ui.spacing_mut().item_spacing.y = 2.0;
                for lang in crate::i18n::Lang::TOUTES.iter().copied() {
                    let tex = self
                        .interface
                        .stitch_tex
                        .as_ref()
                        .and_then(|t| t.flag(lang));
                    let clic = match tex {
                        Some(id) => {
                            let img = egui::load::SizedTexture::new(id, egui::vec2(24.0, 16.0));
                            ui.add(egui::Button::image(img)).clicked()
                        }
                        None => ui
                            .selectable_value(&mut self.interface.lang, lang, lang.code())
                            .clicked(),
                    };
                    if clic {
                        self.interface.lang = lang;
                        ui.memory_mut(|mem| mem.close_popup());
                    }
                }
            },
        );
        if self.interface.lang != avant {
            self.config.language = Some(self.interface.lang);
            self.persist();
            // Recharge la fonte non latine pour la nouvelle langue (et libere
            // celle de l'ancienne, absente de la nouvelle FontDefinitions).
            // set_fonts ne prend effet qu'a la frame suivante : acceptable ici,
            // le popup vient de se fermer, il n'y a pas de texte non latin a
            // rendre dans la meme frame.
            crate::ds::install_fonts(ui.ctx(), self.interface.lang);
        }
    }

    /// Actions mode compact : deux boutons neutres sombres cote a cote pleine
    /// largeur (Quitter / Reinitialiser le cycle). Le bouton Quitter remplace
    /// l'ancien "Tout retirer" (demande utilisateur) : action immediate, sans
    /// confirmation, meme logique que le menu tray (App::action_quitter).
    pub(crate) fn ui_actions_destructives_compact(&mut self, ui: &mut egui::Ui) {
        let w = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0;
        ui.horizontal(|ui| {
            let ctx = ui.ctx().clone();
            // Phase 8 (quota d'icones) : plus de glyphe LogOut. Le signal
            // visuel de danger, porte auparavant par le glyphe rouge, passe au
            // texte du libelle lui-meme (COLOR_ERROR) ; button_icon_text_centered
            // ne peint pas le texte dans une couleur choisie, d'ou le passage a
            // button_neutral_sized (RichText coloree), meme pattern que le
            // reste du fichier (ex. Parametres dans ui_bas.rs).
            if button_neutral_sized(
                ui,
                egui::RichText::new(tr(self.interface.lang, TrKey::BtnQuitter)).color(COLOR_ERROR),
                w,
                BTN_H_MD,
            )
            .clicked()
            {
                self.action_quitter(&ctx, "quit-bouton");
            }
            // Icone bitmap retiree (Phase 8, quota d'icones) : texte seul.
            if button_icon_text_centered(
                ui,
                w,
                BTN_H_MD,
                None,
                None,
                tr(self.interface.lang, TrKey::BtnReinitialiserCycle),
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
                self.rotation.interval_input.clone(),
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
            egui::TextEdit::singleline(&mut self.rotation.interval_input)
                .desired_width(field_w)
                .font(egui::FontId::proportional(STAT_TEXT_SIZE))
                .margin(egui::Margin::symmetric(5.0, 0.0))
                .horizontal_align(egui::Align::Center),
        );
        if resp.lost_focus() {
            if let Ok(v) = self.rotation.interval_input.parse::<u64>() {
                self.config.interval_secs = v.max(MIN_INTERVAL_SECS);
            }
            // Resynchronise toujours le champ sur la valeur reelle.
            self.rotation.interval_input = self.config.interval_secs.to_string();
            self.persist();
        }
    }
}
