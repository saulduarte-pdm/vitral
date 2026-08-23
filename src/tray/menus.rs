//! Mise a jour en place du sous-menu Profils.

use tray_icon::menu::{CheckMenuItem, MenuId};

use crate::i18n::{tr, Lang, TrKey};
use crate::profil::Profil;

use super::{profil_specs, CibleProfil, Tray};

impl Tray {
    /// Met a jour EN PLACE le libelle du sous-menu Profils et ses enfants
    /// (sous-lot 3b, puis profil virtuel Favoris au lot 4c-c) : retexte le
    /// sous-menu, retire les anciens enfants un a un puis ajoute les
    /// nouveaux, coche celui qui est actif.
    ///
    /// `profil_ids` est rempli avec (id, cible) au meme index que les
    /// entrees de `profil_specs` : c'est cette cible typee qui identifie
    /// l'entree lors du clic, jamais son libelle traduit.
    ///
    /// Le sous-menu n'est PLUS JAMAIS grise : `profil_specs` ajoute toujours
    /// l'entree Favoris en derniere position, la liste de specs n'est donc
    /// jamais vide meme sans aucun profil reel.
    pub fn set_profils(
        &mut self,
        lang: Lang,
        profils: &[Profil],
        actif: &str,
        favoris_actif: bool,
    ) {
        self.profils_submenu
            .set_text(tr(lang, TrKey::TrayProfilsSousMenu));
        for ancien in self.profil_children.drain(..) {
            let _ = self
                .profils_submenu
                .remove(&ancien as &dyn tray_icon::menu::IsMenuItem);
        }
        let specs = profil_specs(lang, profils, actif, favoris_actif);
        let mut nouveaux_enfants: Vec<CheckMenuItem> = Vec::new();
        let mut nouveaux_ids: Vec<(MenuId, CibleProfil)> = Vec::new();
        for spec in specs {
            let item = CheckMenuItem::new(spec.libelle, true, spec.coche, None);
            let _ = self
                .profils_submenu
                .append(&item as &dyn tray_icon::menu::IsMenuItem);
            nouveaux_ids.push((item.id().clone(), spec.cible));
            nouveaux_enfants.push(item);
        }
        self.profils_submenu.set_enabled(true);
        self.profil_children = nouveaux_enfants;
        *self.profil_ids.lock().unwrap() = nouveaux_ids;
    }
}
