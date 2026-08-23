//! Mises a jour d'etat en place du menu tray : icone, tooltip, libelles
//! d'items existants, sans reconstruction de la structure du menu.
//!
//! Contient `Tray::set_state`, `Tray::set_pause`, `Tray::tooltip_texte`,
//! `Tray::set_ecrans_actifs`, `Tray::set_ban_etats`, `Tray::set_favoris_etats`
//! et `Tray::set_lang`.

use crate::i18n::{tr, Lang, TrKey};

use super::icones::charger_icone_menu;
use super::icones::make_icon;
use super::{ban_specs, favoris_specs, EtatBanEcran, EtatFavoriEcran, Tray};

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

    /// Reconstruit les items de seek ET ban du menu pour qu'ils ne listent que
    /// les ecrans actifs donnes (connectes et non exclus par l'utilisateur).
    ///
    /// Sans effet si `actifs` est identique a la liste deja representee (dans
    /// la langue deja construite). Sinon : delegue a `rebuild_items_ecrans`.
    pub fn set_ecrans_actifs(&mut self, actifs: &[usize]) {
        if actifs == self.ecrans_seek.as_slice() {
            return;
        }
        // Reconstruit dans la langue deja utilisee pour les items courants :
        // set_ecrans_actifs ne change pas la langue, seule la liste d'ecrans.
        self.rebuild_items_ecrans(self.lang_seek, actifs);
    }

    /// Met a jour les libelles ET les icones des items ban DEJA PRESENTS dans
    /// le menu, sans reconstruire celui-ci (contrairement a
    /// `rebuild_items_ecrans`).
    ///
    /// Le fond courant d'un ecran change a chaque rotation (toutes les
    /// quelques minutes) : reconstruire tout le menu a chaque fois serait
    /// couteux pour rien, alors que retexter/reicone les items existants est
    /// bon marche. Memorise `etats` dans `self.etats_ban` dans tous les cas
    /// (y compris quand le nombre ne correspond pas), pour que la
    /// reconstruction suivante (via `set_ecrans_actifs`) reparte de la bonne
    /// donnee. Si les ecrans de `etats` ne sont pas EXACTEMENT ceux que
    /// representent les items en place (`ecrans_seek`), ne touche a rien
    /// d'autre : la reconstruction viendra a la frame suivante. Comparer les
    /// indices d'ecran et pas seulement leur nombre est indispensable : deux
    /// listes de meme longueur mais d'ecrans differents (par ex. [0, 2] qui
    /// devient [1, 2]) poseraient un libelle "Ecran 2" sur un item dont
    /// l'identifiant est encore associe a l'ecran 1 dans `ban_ids`, donc un
    /// clic bannirait le fond d'un autre ecran que celui affiche.
    pub fn set_ban_etats(&mut self, lang: Lang, etats: &[EtatBanEcran]) {
        self.etats_ban = etats.to_vec();
        let memes_ecrans = etats.len() == self.ban_items.len()
            && etats.len() == self.ecrans_seek.len()
            && etats
                .iter()
                .zip(&self.ecrans_seek)
                .all(|(e, &ecran)| e.ecran == ecran);
        if !memes_ecrans {
            return;
        }
        let labels = ban_specs(lang, etats);
        for i in 0..self.ban_items.len() {
            self.ban_items[i].set_text(labels[i].1.clone());
            // Le libelle porte le nom du fond courant, qui change a chaque
            // rotation ; l'icone, elle, ne depend que de `deja_banni`. La
            // reposer a chaque rotation fuyait un HBITMAP par ecran et par
            // tick (voir `ban_icones_posees`).
            if self.ban_icones_posees[i] != etats[i].deja_banni {
                let icone = if etats[i].deja_banni {
                    self.icone_debannir.clone()
                } else {
                    self.icone_bannir.clone()
                };
                self.ban_items[i].set_icon(Some(icone));
                self.ban_icones_posees[i] = etats[i].deja_banni;
            }
        }
    }

    /// Met a jour les libelles ET les icones des items favoris DEJA PRESENTS
    /// dans le menu, sans reconstruire celui-ci (contrairement a
    /// `rebuild_items_ecrans`). STRICTEMENT calque sur `set_ban_etats` : voir
    /// son commentaire pour le detail du raisonnement (cout d'une
    /// reconstruction complete a chaque rotation, piege de la comparaison par
    /// longueur seule plutot que par indices d'ecran).
    pub fn set_favoris_etats(&mut self, lang: Lang, etats: &[EtatFavoriEcran]) {
        self.etats_favoris = etats.to_vec();
        let memes_ecrans = etats.len() == self.favoris_items.len()
            && etats.len() == self.ecrans_seek.len()
            && etats
                .iter()
                .zip(&self.ecrans_seek)
                .all(|(e, &ecran)| e.ecran == ecran);
        if !memes_ecrans {
            return;
        }
        let labels = favoris_specs(lang, etats);
        for i in 0..self.favoris_items.len() {
            self.favoris_items[i].set_text(labels[i].1.clone());
            // Meme motif que `set_ban_etats` : icone reposee seulement sur un
            // vrai changement de `deja_favori` (voir `favoris_icones_posees`).
            if self.favoris_icones_posees[i] != etats[i].deja_favori {
                let icone = if etats[i].deja_favori {
                    self.icone_retirer_favori.clone()
                } else {
                    self.icone_favori.clone()
                };
                self.favoris_items[i].set_icon(Some(icone));
                self.favoris_icones_posees[i] = etats[i].deja_favori;
            }
        }
    }

    /// Retexte tous les items conserves dans la nouvelle langue et reconstruit
    /// les items de seek (meme liste d'ecrans, nouveaux libelles). A appeler
    /// par `App::update` quand la langue effective change ; l'appelant doit
    /// rappeler `set_state` juste apres pour que le tooltip refletee le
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
        self.review_item.set_text(tr(lang, TrKey::BtnRevoirEnCours));
        self.blackout_item
            .set_text(tr(lang, TrKey::TrayEcranNoirQuitter));
        self.show_item.set_text(tr(lang, TrKey::TrayOuvrirFenetre));
        self.quit_item.set_text(tr(lang, TrKey::BtnQuitter));
        self.profils_submenu
            .set_text(tr(lang, TrKey::TrayProfilsSousMenu));

        // Reconstruction forcee des items de seek et ban pour la nouvelle
        // langue : meme liste d'ecrans, mais rebuild_items_ecrans ecrit
        // lang_seek = lang, ce qui rend le prochain set_ecrans_actifs coherent.
        let actifs = self.ecrans_seek.clone();
        self.rebuild_items_ecrans(lang, &actifs);

        let _ = self
            .icon
            .set_tooltip(Some(Self::tooltip_texte(self.last_running, None, lang)));
    }
}
