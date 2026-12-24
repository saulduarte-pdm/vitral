//! Mises a jour d'etat en place du menu tray : icone, tooltip, libelles
//! d'items existants, sans reconstruction de la structure du menu.
//!
//! Contient `Tray::set_state`, `Tray::set_pause`, `Tray::tooltip_texte`
//! et `Tray::set_lang`.

use crate::config::Coquille;
use crate::i18n::{tr, Lang, TrKey};

use super::icones::charger_icone_menu;
use super::icones::make_icon;
use super::Tray;

impl Tray {
    /// Met a jour l'icone et le tooltip selon l'etat de rotation.
    ///
    /// `running` : true = rotation active, false = en pause.
    /// `prochain` : heure locale du prochain changement (heures, minutes),
    ///   utilisee uniquement quand `running` est true. Si None et running,
    ///   tooltip generique "rotation active". `lang` : langue effective courante.
    pub fn set_state(&mut self, running: bool, prochain: Option<(u32, u32)>, lang: Lang) {
        // Libelle dynamique comme la maquette : "Arrêter" quand la rotation
        // tourne, "Démarrer" quand elle est arretee. Retexte a chaque appel :
        // aucun objet GDI en jeu.
        self.startstop_item.set_text(tr(
            lang,
            if running {
                TrKey::BtnArreter
            } else {
                TrKey::BtnDemarrer
            },
        ));
        // Les ICONES, elles, ne sont reposees que sur un vrai changement
        // d'etat : carre "arreter" quand la rotation tourne, triangle
        // "demarrer" quand elle est arretee. Voir `icones_running_posees`
        // (fuite de HBITMAP dans muda a chaque `set_icon`).
        if self.icones_running_posees != Some(running) {
            let _ = self.icon.set_icon(Some(make_icon(!running)));
            self.startstop_item.set_icon(Some(charger_icone_menu(
                if running { "arreter" } else { "demarrer" },
                false,
            )));
            self.icones_running_posees = Some(running);
        }
        // Le tooltip porte l'heure du prochain fond : rafraichi a chaque appel
        // (Shell_NotifyIcon, aucun objet GDI en jeu).
        let _ = self
            .icon
            .set_tooltip(Some(Self::tooltip_texte(running, prochain, lang)));
        // Memorise pour que set_lang puisse retexter startstop_item sans
        // dependre d'un rappel de set_state par l'appelant.
        self.last_running = running;
    }

    /// Retexte l'item de pause du menu tray selon l'etat de pause courant :
    /// "Pause" quand la rotation tourne normalement, "Reprendre" quand elle
    /// est suspendue.
    pub fn set_pause(&mut self, en_pause: bool, lang: Lang) {
        self.pause_item.set_text(tr(
            lang,
            if en_pause {
                TrKey::TrayReprendre
            } else {
                TrKey::TrayPause
            },
        ));
        // Memorise pour que set_lang puisse retexter pause_item sans dependre
        // d'un rappel de set_pause par l'appelant.
        self.last_pause = en_pause;
    }

    /// Coche l'interface effectivement peinte dans le sous-menu « Interface ».
    pub fn set_coquille(&mut self, coquille: Coquille) {
        self.legacy_item.set_checked(coquille == Coquille::Legacy);
        self.moderne_item.set_checked(coquille == Coquille::Moderne);
    }

    /// Construit le texte du tooltip a partir de l'etat de rotation. Le nom du
    /// produit est un nom propre : jamais traduit, y compris dans le tooltip.
    fn tooltip_texte(running: bool, prochain: Option<(u32, u32)>, lang: Lang) -> String {
        let nom = crate::APP_NAME;
        if running {
            match prochain {
                Some((h, m)) => format!(
                    "{nom} - {}{:02}:{:02}",
                    tr(lang, TrKey::TrayTooltipProchainFondPrefixe),
                    h,
                    m
                ),
                None => format!("{nom} - {}", tr(lang, TrKey::TrayTooltipRotationActive)),
            }
        } else {
            format!("{nom} - {}", tr(lang, TrKey::TrayTooltipRotationPause))
        }
    }

    /// Retexte tous les items conserves dans la nouvelle langue. A appeler
    /// par `App::update` quand la langue effective change ; l'appelant doit
    /// rappeler `set_state` juste apres pour que le tooltip reflete le
    /// `prochain` fond exact (non connu ici), solution la plus simple retenue
    /// plutot que de faire porter cette donnee par `set_lang`.
    pub fn set_lang(&mut self, lang: Lang) {
        self.startstop_item.set_text(tr(
            lang,
            if self.last_running {
                TrKey::BtnArreter
            } else {
                TrKey::BtnDemarrer
            },
        ));
        self.next_item.set_text(tr(lang, TrKey::BtnFondSuivant));
        self.previous_item
            .set_text(tr(lang, TrKey::BtnFondPrecedent));
        self.pause_item.set_text(tr(
            lang,
            if self.last_pause {
                TrKey::TrayReprendre
            } else {
                TrKey::TrayPause
            },
        ));
        self.blackout_item
            .set_text(tr(lang, TrKey::TrayEcranNoirQuitter));
        self.quit_item.set_text(tr(lang, TrKey::BtnQuitter));
        self.profils_submenu
            .set_text(tr(lang, TrKey::TrayProfilsSousMenu));
        self.interface_submenu
            .set_text(tr(lang, TrKey::TrayInterface));
        self.legacy_item.set_text(tr(lang, TrKey::PilleLegacy));
        self.moderne_item.set_text(tr(lang, TrKey::PilleModerne));

        let _ = self
            .icon
            .set_tooltip(Some(Self::tooltip_texte(self.last_running, None, lang)));
    }
}
