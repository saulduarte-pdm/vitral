//! Reconstruction et mise a jour en place des groupes d'items par ecran
//! (seek, ban, historique, favoris) et du sous-menu Profils.
//!
//! Contient `Tray::rebuild_items_ecrans`, `Tray::set_historique`,
//! `Tray::construire_entree_historique` et `Tray::set_profils`.

use std::path::PathBuf;

use tray_icon::menu::{CheckMenuItem, IconMenuItem, MenuId, Submenu};

use crate::i18n::{tr, Lang, TrKey};
use crate::profil::Profil;

use super::{
    actions_historique_specs, ban_specs, favoris_specs, historique_specs, profil_specs, seek_specs,
    ActionHistorique, CibleProfil, EntreeHistorique, EntreeMenuHistorique, EtatBanEcran,
    EtatFavoriEcran, IdActionHistorique, Tray, SEEK_INSERT_POS,
};

impl Tray {
    /// Corps commun de reconstruction des QUATRE groupes d'items par ecran
    /// (seek, ban, historique, favoris), partage par `set_ecrans_actifs`
    /// (memes ecrans, langue inchangee) et `set_lang` (memes ecrans, nouvelle
    /// langue).
    ///
    /// Retire du menu TOUS les items seek, PUIS tous les items ban, PUIS tous
    /// les sous-menus historique, PUIS tous les items favoris ; reconstruit
    /// chaque groupe depuis sa fonction `*_specs` (en composant les etats :
    /// pour chaque ecran de `actifs`, l'etat memorise dans le champ dedie
    /// s'il existe, sinon un etat par defaut), puis reinsere dans l'ordre :
    /// items seek a `SEEK_INSERT_POS + i`, items ban a `SEEK_INSERT_POS +
    /// seek_items.len() + j`, sous-menus historique a `... + ban_items.len()
    /// + k`, items favoris a `... + hist_submenus.len() + m`. Le nombre
    /// d'items de chaque groupe suit celui des items de seek (un par ecran
    /// actif, sauf seek qui en a trois) : pas de constante fixe, voir le
    /// commentaire de `SEEK_INSERT_POS`.
    pub(super) fn rebuild_items_ecrans(&mut self, lang: Lang, actifs: &[usize]) {
        for item in &self.seek_items {
            let _ = self.menu.remove(item as &dyn tray_icon::menu::IsMenuItem);
        }
        for item in &self.ban_items {
            let _ = self.menu.remove(item as &dyn tray_icon::menu::IsMenuItem);
        }
        for submenu in &self.hist_submenus {
            let _ = self
                .menu
                .remove(submenu as &dyn tray_icon::menu::IsMenuItem);
        }
        for item in &self.favoris_items {
            let _ = self.menu.remove(item as &dyn tray_icon::menu::IsMenuItem);
        }

        let mut nouveaux_seek_items: Vec<IconMenuItem> = Vec::new();
        let mut nouveaux_seek_ids: Vec<(MenuId, usize, i64)> = Vec::new();
        for (ecran, secs, label) in seek_specs(lang, actifs) {
            let item = IconMenuItem::new(label, true, Some(self.icone_seek.clone()), None);
            nouveaux_seek_ids.push((item.id().clone(), ecran, secs));
            nouveaux_seek_items.push(item);
        }

        let nouveaux_etats_ban: Vec<EtatBanEcran> = actifs
            .iter()
            .map(|&ecran| {
                self.etats_ban
                    .iter()
                    .find(|e| e.ecran == ecran)
                    .cloned()
                    .unwrap_or(EtatBanEcran {
                        ecran,
                        nom: String::new(),
                        deja_banni: false,
                    })
            })
            .collect();
        let mut nouveaux_ban_items: Vec<IconMenuItem> = Vec::new();
        let mut nouveaux_ban_ids: Vec<(MenuId, usize)> = Vec::new();
        for (etat, (ecran, label)) in nouveaux_etats_ban
            .iter()
            .zip(ban_specs(lang, &nouveaux_etats_ban))
        {
            let icone = if etat.deja_banni {
                self.icone_debannir.clone()
            } else {
                self.icone_bannir.clone()
            };
            let item = IconMenuItem::new(label, true, Some(icone), None);
            nouveaux_ban_ids.push((item.id().clone(), ecran));
            nouveaux_ban_items.push(item);
        }

        // Troisieme groupe : sous-menus historique. Meme composition que les
        // etats ban ci-dessus : pour chaque ecran de `actifs`, l'entree
        // memorisee dans `self.entrees_hist` s'il en existe une, sinon un
        // historique vide.
        let nouvelles_entrees_hist: Vec<EntreeHistorique> = actifs
            .iter()
            .map(|&ecran| {
                self.entrees_hist
                    .iter()
                    .find(|e| e.ecran == ecran)
                    .cloned()
                    .unwrap_or(EntreeHistorique {
                        ecran,
                        medias: Vec::new(),
                    })
            })
            .collect();
        let mut nouveaux_hist_submenus: Vec<Submenu> = Vec::new();
        let mut nouveaux_hist_children: Vec<Vec<EntreeMenuHistorique>> = Vec::new();
        let mut nouveaux_hist_ids: Vec<IdActionHistorique> = Vec::new();
        for (ecran, label, enfants) in historique_specs(lang, &nouvelles_entrees_hist) {
            let submenu = Submenu::new(label, !enfants.is_empty());
            let mut children_submenus: Vec<EntreeMenuHistorique> = Vec::new();
            for (chemin, nom, deja_favori, deja_banni) in enfants {
                let (entree, mut ids) = self.construire_entree_historique(
                    lang,
                    ecran,
                    chemin,
                    nom,
                    deja_favori,
                    deja_banni,
                );
                let _ = submenu.append(&entree.submenu as &dyn tray_icon::menu::IsMenuItem);
                nouveaux_hist_ids.append(&mut ids);
                children_submenus.push(entree);
            }
            nouveaux_hist_submenus.push(submenu);
            nouveaux_hist_children.push(children_submenus);
        }

        // Quatrieme groupe : items favoris. Meme composition que les etats
        // ban ci-dessus : pour chaque ecran de `actifs`, l'etat memorise dans
        // `self.etats_favoris` s'il existe, sinon un etat a nom vide et
        // `deja_favori` faux.
        let nouveaux_etats_favoris: Vec<EtatFavoriEcran> = actifs
            .iter()
            .map(|&ecran| {
                self.etats_favoris
                    .iter()
                    .find(|e| e.ecran == ecran)
                    .cloned()
                    .unwrap_or(EtatFavoriEcran {
                        ecran,
                        nom: String::new(),
                        deja_favori: false,
                    })
            })
            .collect();
        let mut nouveaux_favoris_items: Vec<IconMenuItem> = Vec::new();
        let mut nouveaux_favoris_ids: Vec<(MenuId, usize)> = Vec::new();
        for (etat, (ecran, label)) in nouveaux_etats_favoris
            .iter()
            .zip(favoris_specs(lang, &nouveaux_etats_favoris))
        {
            let icone = if etat.deja_favori {
                self.icone_retirer_favori.clone()
            } else {
                self.icone_favori.clone()
            };
            let item = IconMenuItem::new(label, true, Some(icone), None);
            nouveaux_favoris_ids.push((item.id().clone(), ecran));
            nouveaux_favoris_items.push(item);
        }

        for (offset, item) in nouveaux_seek_items.iter().enumerate() {
            let _ = self.menu.insert(
                item as &dyn tray_icon::menu::IsMenuItem,
                SEEK_INSERT_POS + offset,
            );
        }
        let ban_insert_base = SEEK_INSERT_POS + nouveaux_seek_items.len();
        for (offset, item) in nouveaux_ban_items.iter().enumerate() {
            let _ = self.menu.insert(
                item as &dyn tray_icon::menu::IsMenuItem,
                ban_insert_base + offset,
            );
        }
        let hist_insert_base = ban_insert_base + nouveaux_ban_items.len();
        for (offset, submenu) in nouveaux_hist_submenus.iter().enumerate() {
            let _ = self.menu.insert(
                submenu as &dyn tray_icon::menu::IsMenuItem,
                hist_insert_base + offset,
            );
        }
        let favoris_insert_base = hist_insert_base + nouveaux_hist_submenus.len();
        for (offset, item) in nouveaux_favoris_items.iter().enumerate() {
            let _ = self.menu.insert(
                item as &dyn tray_icon::menu::IsMenuItem,
                favoris_insert_base + offset,
            );
        }

        *self.seek_ids.lock().unwrap() = nouveaux_seek_ids;
        *self.ban_ids.lock().unwrap() = nouveaux_ban_ids;
        *self.hist_ids.lock().unwrap() = nouveaux_hist_ids;
        *self.favoris_ids.lock().unwrap() = nouveaux_favoris_ids;
        self.seek_items = nouveaux_seek_items;
        self.ban_items = nouveaux_ban_items;
        // Les icones des nouveaux items ban viennent d'etre choisies d'apres
        // `deja_banni` ci-dessus : le cache est le reflet exact de ce qui est
        // pose sur les items (invariant de `ban_icones_posees`).
        self.ban_icones_posees = nouveaux_etats_ban.iter().map(|e| e.deja_banni).collect();
        self.etats_ban = nouveaux_etats_ban;
        self.hist_submenus = nouveaux_hist_submenus;
        self.hist_children = nouveaux_hist_children;
        self.entrees_hist = nouvelles_entrees_hist;
        self.favoris_items = nouveaux_favoris_items;
        // Meme motif que `ban_icones_posees` ci-dessus.
        self.favoris_icones_posees = nouveaux_etats_favoris
            .iter()
            .map(|e| e.deja_favori)
            .collect();
        self.etats_favoris = nouveaux_etats_favoris;
        self.ecrans_seek = actifs.to_vec();
        self.lang_seek = lang;
    }

    /// Met a jour EN PLACE le libelle et les enfants des sous-menus
    /// historique DEJA PRESENTS dans le menu, sans reconstruire celui-ci
    /// (contrairement a `rebuild_items_ecrans`). Meme motif que
    /// `set_ban_etats` : le contenu de l'historique change a chaque rotation,
    /// reconstruire tout le menu a chaque fois serait couteux pour rien.
    ///
    /// Memorise `entrees` dans `self.entrees_hist` dans tous les cas (y
    /// compris quand les ecrans ne correspondent pas), pour que la
    /// reconstruction suivante (via `set_ecrans_actifs`) reparte de la bonne
    /// donnee. Si les ecrans de `entrees` ne sont pas EXACTEMENT ceux que
    /// representent les sous-menus en place (`ecrans_seek`), ne touche a rien
    /// d'autre : la reconstruction viendra a la frame suivante. Comparer les
    /// indices d'ecran et pas seulement leur nombre est indispensable, meme
    /// piege que documente sur `set_ban_etats` : deux listes de meme longueur
    /// mais d'ecrans differents poseraient les enfants d'un ecran sur le
    /// sous-menu d'un autre.
    ///
    /// Un ecran dont l'historique est vide donne un sous-menu desactive
    /// (`set_enabled(false)`) ; des qu'il a au moins une entree il redevient
    /// actif.
    ///
    /// Deux chemins par ecran, et c'est le coeur de la correction de la fuite
    /// GDI du menu tray :
    ///
    /// - le NOMBRE d'entrees de l'ecran est inchange (cas de tres loin le plus
    ///   frequent : historique stabilise a sa taille max, une rotation ne fait
    ///   que decaler les medias) -> AUCUN item n'est cree ni detruit. Le
    ///   sous-menu d'entree est retexte au nom du nouveau media et ses quatre
    ///   items d'action sont retextes depuis `actions_historique_specs`. Voir
    ///   `EntreeMenuHistorique` : recreer ces items fuyait un HBITMAP par item
    ///   "Afficher" et par rotation ;
    /// - le nombre change (remplissage 0 -> 1 -> ... au demarrage, ou
    ///   historique tronque) -> reconstruction complete des enfants de cet
    ///   ecran, comme avant.
    ///
    /// Dans LES DEUX CAS `hist_ids` est reconstruit integralement et republie
    /// d'un seul bloc : reutiliser un item ne veut jamais dire reutiliser son
    /// ancien mapping. Chaque id conserve est reassocie au `PathBuf` du slot
    /// courant, sinon un clic sur une entree pointerait vers le media
    /// precedent.
    pub fn set_historique(&mut self, lang: Lang, entrees: &[EntreeHistorique]) {
        self.entrees_hist = entrees.to_vec();
        let memes_ecrans = entrees.len() == self.hist_submenus.len()
            && entrees.len() == self.ecrans_seek.len()
            && entrees
                .iter()
                .zip(&self.ecrans_seek)
                .all(|(e, &ecran)| e.ecran == ecran);
        if !memes_ecrans {
            return;
        }
        let specs = historique_specs(lang, entrees);
        let mut nouveaux_hist_ids: Vec<IdActionHistorique> = Vec::new();
        for (i, (ecran, label, enfants)) in specs.into_iter().enumerate() {
            let submenu = &self.hist_submenus[i];
            submenu.set_text(&label);
            let vide = enfants.is_empty();
            if enfants.len() == self.hist_children[i].len() {
                // Meme nombre d'entrees : mise a jour EN PLACE, aucun item
                // cree ni detruit.
                for (entree, (chemin, nom, deja_favori, deja_banni)) in
                    self.hist_children[i].iter().zip(enfants)
                {
                    entree.submenu.set_text(&nom);
                    for (item, spec) in entree.actions.iter().zip(actions_historique_specs(
                        lang,
                        deja_favori,
                        deja_banni,
                    )) {
                        item.set_text(&spec.libelle);
                        nouveaux_hist_ids.push((
                            item.id().clone(),
                            ecran,
                            chemin.clone(),
                            spec.action,
                        ));
                    }
                }
            } else {
                for ancien in self.hist_children[i].drain(..) {
                    let _ = submenu.remove(&ancien.submenu as &dyn tray_icon::menu::IsMenuItem);
                }
                let mut nouveaux_enfants: Vec<EntreeMenuHistorique> = Vec::new();
                for (chemin, nom, deja_favori, deja_banni) in enfants {
                    let (entree, mut ids) = self.construire_entree_historique(
                        lang,
                        ecran,
                        chemin,
                        nom,
                        deja_favori,
                        deja_banni,
                    );
                    let _ = submenu.append(&entree.submenu as &dyn tray_icon::menu::IsMenuItem);
                    nouveaux_hist_ids.append(&mut ids);
                    nouveaux_enfants.push(entree);
                }
                self.hist_children[i] = nouveaux_enfants;
            }
            submenu.set_enabled(!vide);
        }
        *self.hist_ids.lock().unwrap() = nouveaux_hist_ids;
    }

    /// Construit le sous-menu d'ENTREE d'un media d'historique : ses quatre
    /// items d'action (Afficher, Favori, Ban, Ouvrir l'emplacement, voir
    /// `actions_historique_specs`), partage par `rebuild_items_ecrans` et
    /// `set_historique` pour ne jamais dupliquer cette construction.
    ///
    /// Renvoie l'entree (sous-menu + ses quatre items d'action conserves, voir
    /// `EntreeMenuHistorique`) ainsi que les identifiants de ces quatre items
    /// (id, ecran, chemin, action portee) a fusionner dans `hist_ids`.
    ///
    /// Icone : muda ne permet pas de poser une icone sur un `Submenu` -- voir
    /// le commentaire du champ `icone_historique`. Elle est donc posee sur
    /// l'item "Afficher" uniquement.
    fn construire_entree_historique(
        &self,
        lang: Lang,
        ecran: usize,
        chemin: PathBuf,
        nom: String,
        deja_favori: bool,
        deja_banni: bool,
    ) -> (EntreeMenuHistorique, Vec<IdActionHistorique>) {
        let entree_submenu = Submenu::new(nom, true);
        let mut ids = Vec::with_capacity(4);
        let mut actions = Vec::with_capacity(4);
        for spec in actions_historique_specs(lang, deja_favori, deja_banni) {
            let icone = if spec.action == ActionHistorique::Afficher {
                Some(self.icone_historique.clone())
            } else {
                None
            };
            let item = IconMenuItem::new(spec.libelle, true, icone, None);
            let _ = entree_submenu.append(&item as &dyn tray_icon::menu::IsMenuItem);
            ids.push((item.id().clone(), ecran, chemin.clone(), spec.action));
            actions.push(item);
        }
        (
            EntreeMenuHistorique {
                submenu: entree_submenu,
                actions,
            },
            ids,
        )
    }

    /// Met a jour EN PLACE le libelle du sous-menu Profils et ses enfants
    /// (sous-lot 3b, puis profil virtuel Favoris au lot 4c-c). Meme motif que
    /// `set_historique` : retexte le sous-menu, retire les anciens enfants un
    /// a un puis ajoute les nouveaux, coche celui qui est actif.
    /// Contrairement a `set_historique`, ce sous-menu ne depend pas des
    /// ecrans : aucune condition sur `ecrans_seek` ici.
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
