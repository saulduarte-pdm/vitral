//! Mise a jour en place du sous-menu Profils et des sous-menus par ecran.

use tray_icon::menu::{CheckMenuItem, MenuId, MenuItem, Submenu};

use crate::i18n::{tr, Lang, TrKey};
use crate::profil::Profil;

use super::{profil_specs, specs_sous_menus_ecrans, CibleProfil, EtatEcran, Tray};

/// Index d'insertion du premier sous-menu par ecran dans le menu principal.
///
/// Structure figee du menu plat construit par `Tray::new` (les six premiers
/// items -- entete, separateur, startstop, next, previous, pause -- ne
/// changent jamais de nombre pendant la vie du processus) :
///     0 entete, 1 separateur, 2 startstop, 3 next, 4 previous, 5 pause,
///     6 separateur, 7 profils_submenu, 8 separateur, 9 blackout, 10 quit,
///     11 separateur, 12 interface_submenu
/// Les sous-menus par ecran s'inserent donc a partir de l'index 6, juste
/// apres "Pause" et avant le separateur qui precede "Profils".
const POSITION_SOUS_MENUS_ECRANS: usize = 6;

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
        hors_favoris_actif: bool,
    ) {
        self.profils_submenu
            .set_text(tr(lang, TrKey::TrayProfilsSousMenu));
        for ancien in self.profil_children.drain(..) {
            let _ = self
                .profils_submenu
                .remove(&ancien as &dyn tray_icon::menu::IsMenuItem);
        }
        let specs = profil_specs(lang, profils, actif, favoris_actif, hors_favoris_actif);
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

    /// Met a jour EN PLACE les sous-menus tray par ecran (lot 2) : retire du
    /// menu principal tous les sous-menus actuellement installes, recalcule
    /// les specs via `specs_sous_menus_ecrans`, puis reinstalle un sous-menu
    /// par ecran a partir de `POSITION_SOUS_MENUS_ECRANS`.
    ///
    /// Contrairement a `set_profils` (un seul `Submenu` retexte en place),
    /// ici le NOMBRE de sous-menus peut changer (branchement/debranchement
    /// d'un ecran) : on retire donc les anciens et on recree les nouveaux a
    /// chaque appel, plutot que de tenter une mise a jour en place item par
    /// item.
    ///
    /// IMPORTANT anti-fuite GDI : les items par ecran sont des `MenuItem`
    /// NUS, jamais des `IconMenuItem`. Voir le commentaire de
    /// `icones_running_posees` dans `src/tray/mod.rs` -- chaque `set_icon`
    /// de muda cree un HBITMAP jamais detruit ; ces sous-menus sont
    /// reconstruits a chaque changement de fond, une icone par item fuirait
    /// des objets GDI a la rotation jusqu'a epuisement du quota du
    /// processus.
    ///
    /// `ecran_ids` est rempli avec (id, ecran, action) pour chaque item de
    /// chaque sous-menu : c'est ce triplet, jamais un indice de position,
    /// qui identifie l'entree lors du clic (voir `TrayAction::Ecran`).
    pub fn set_ecrans(&mut self, lang: Lang, etats: &[EtatEcran]) {
        for ancien in self.ecrans_submenus.drain(..) {
            let _ = self
                .menu
                .remove(&ancien as &dyn tray_icon::menu::IsMenuItem);
        }

        let specs = specs_sous_menus_ecrans(lang, etats);
        let mut nouveaux_submenus: Vec<Submenu> = Vec::new();
        let mut nouveaux_ids: Vec<(MenuId, usize, super::ActionEcran)> = Vec::new();

        for (position, (spec, etat)) in specs.iter().zip(etats.iter()).enumerate() {
            // Ecran sans fond courant (nom vide) : le sous-menu entier est
            // desactive, ses items n'ont aucun sens sans fond courant.
            // `specs_sous_menus_ecrans` produit ses specs dans l'ordre exact
            // de `etats` (un `map` un-a-un), le zip est donc sur.
            let submenu = Submenu::new(&spec.titre, !etat.nom.is_empty());
            for item in &spec.items {
                let menu_item = MenuItem::new(&item.libelle, true, None);
                let _ = submenu.append(&menu_item as &dyn tray_icon::menu::IsMenuItem);
                nouveaux_ids.push((menu_item.id().clone(), spec.ecran, item.action.clone()));
            }
            let _ = self.menu.insert(
                &submenu as &dyn tray_icon::menu::IsMenuItem,
                POSITION_SOUS_MENUS_ECRANS + position,
            );
            nouveaux_submenus.push(submenu);
        }

        self.ecrans_submenus = nouveaux_submenus;
        *self.ecran_ids.lock().unwrap() = nouveaux_ids;
    }
}

#[cfg(test)]
mod position_sous_menus_ecrans_tests {
    use super::POSITION_SOUS_MENUS_ECRANS;

    #[test]
    fn position_correspond_a_la_structure_documentee_du_menu_plat() {
        // Documente la structure figee du menu construit par `Tray::new` :
        // 0 entete, 1 separateur, 2 startstop, 3 next, 4 previous, 5 pause,
        // 6 separateur, 7 profils_submenu, 8 separateur, 9 blackout, 10 quit,
        // 11 separateur, 12 interface_submenu.
        // Les sous-menus par ecran s'inserent a partir de l'index 6, avant ce
        // separateur, ce qui les place juste apres Pause.
        assert_eq!(POSITION_SOUS_MENUS_ECRANS, 6);
    }
}
