use std::path::{Path, PathBuf};

use crate::i18n::{tr, Lang, TrKey};

/// Nombre maximal de tentatives de tirage par ecran dans plan_batch et replace_on_screen.
///
/// Garde-fou contre les boucles quasi-infinies quand la playlist ne contient que
/// des videos deferrees ou des chemins inacceptables.
pub(crate) const MAX_TENTATIVES_TIRAGE: usize = 1024;

/// Resultat de l'evaluation de l'etat de rotation, pour le libelle de statut.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum RotationStatus {
    /// Aucune image scannee (dossiers vides ou non rafraichis).
    NoImages,
    /// Des images existent mais toutes ont deja ete vues.
    AllSeen,
    /// Nombre d'images encore non vues a proposer.
    Remaining(usize),
}

/// Determine l'etat de rotation a partir du total d'images scannees (hors
/// bannies) et du nombre d'images non encore vues. Fonction pure (testable).
pub(crate) fn rotation_status(total: usize, unseen: usize) -> RotationStatus {
    if total == 0 {
        RotationStatus::NoImages
    } else if unseen == 0 {
        RotationStatus::AllSeen
    } else {
        RotationStatus::Remaining(unseen)
    }
}

/// Determine si le cycle est epuise (P0-5) : la rotation s'est arretee faute
/// de stock non vu, et une action de relance ("Recommencer le cycle") a du
/// sens. Vrai uniquement pour `AllSeen` hors mode favoris : le mode favoris
/// ignore deliberement `seen` (voir `src/favoris.rs`), y proposer une relance
/// offrirait une action sans effet. Fonction pure (testable).
pub(crate) fn cycle_epuise(statut: RotationStatus, favoris_actif: bool) -> bool {
    matches!(statut, RotationStatus::AllSeen) && !favoris_actif
}

/// Determine le nom de la collection (dossier configure) contenant `path`.
///
/// Cherche le dossier de `folders` le plus specifique (le plus grand nombre
/// de composantes) dont `path` est un descendant, et renvoie son nom (composante
/// finale). Si aucun dossier configure ne correspond, replie sur le nom du
/// dossier parent immediat de `path`. Renvoie une chaine vide si ni l'un ni
/// l'autre n'existe.
///
/// Fonction pure : aucun acces disque (pas de `exists`, `metadata`, etc.).
pub(crate) fn collection_name(path: &Path, folders: &[PathBuf]) -> String {
    let meilleur = folders
        .iter()
        .map(PathBuf::as_path)
        .filter(|dossier| path.starts_with(dossier))
        .max_by_key(|dossier| dossier.components().count());
    match meilleur {
        Some(dossier) => dossier
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        None => path
            .parent()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
    }
}

/// Construit le libelle d'affichage pour une entree du panneau de revue.
///
/// Format : "Écran N -- [video] <collection>" si c'est une video,
///          "Écran N -- <collection>" sinon. La collection est resolue via
/// `collection_name` a partir des dossiers configures. Libelle compose par
/// segments traduits (prefixe "Écran"/"Screen", suffixe "(écran noir)"/
/// "(black screen)") : jamais de template.
pub(crate) fn review_label(screen: usize, path: &Path, folders: &[PathBuf], lang: Lang) -> String {
    let prefixe = tr(lang, TrKey::RotationEcranPrefixe);
    if path.as_os_str().is_empty() {
        return format!(
            "{prefixe} {} -- {}",
            screen + 1,
            tr(lang, TrKey::RotationEcranNoir)
        );
    }
    let collection = collection_name(path, folders);
    let video_prefix = if crate::scanner::is_video(path) {
        tr(lang, TrKey::RotationVideoPrefixe)
    } else {
        ""
    };
    format!("{prefixe} {} -- {video_prefix}{collection}", screen + 1)
}

/// Formate le statut d'erreur pour un lot dont un ou plusieurs ecrans ont
/// echoue lors de l'application (rotation ou "Fond precedent").
///
/// `nb_echecs` : nombre total d'ecrans en erreur dans le lot.
/// `dernier` : description du dernier echec rencontre, au format
/// "ecran N (nom_fichier) : message".
///
/// Fonction pure (testable).
pub(crate) fn format_erreurs_lot(nb_echecs: usize, dernier: &str, lang: Lang) -> String {
    if nb_echecs <= 1 {
        format!("{}{dernier}", tr(lang, TrKey::RotationErreurPrefixe))
    } else {
        format!(
            "{nb_echecs}{}{dernier}",
            tr(lang, TrKey::RotationEcransEnErreurSuffixe)
        )
    }
}

/// Indices des ecrans actifs parmi `0..n`, selon le predicat `connecte`.
///
/// Sert a l'UI pour ne plus afficher les lignes des ecrans debranches ou
/// eteints (le shell continue de les compter dans `n`, mais ils n'ont plus
/// de rectangle valide). Fonction pure (testable) : le predicat encapsule
/// l'appel COM reel (`wallpaper::monitor_connected`), non disponible en test.
pub(crate) fn indices_ecrans_actifs(n: usize, connecte: impl Fn(usize) -> bool) -> Vec<usize> {
    (0..n).filter(|&i| connecte(i)).collect()
}

/// Formate une duree en secondes en chaine lisible.
///
/// Moins d'une heure : "m:ss" (ex. "0:00", "0:59", "12:34").
/// Une heure ou plus : "h:mm:ss" (ex. "1:00:00", "1:23:45").
pub(crate) fn format_duration(secs: u64) -> String {
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    let s = secs % 60;
    if h == 0 {
        format!("{m}:{s:02}")
    } else {
        format!("{h}:{m:02}:{s:02}")
    }
}

/// Calcule les ecrans a servir dans un lot.
///
/// Tous les ecrans (0..n) hors ecrans occupes par une video active,
/// eventuellement restreints a une liste d'ecrans demandes (`restrict`),
/// utilisee pour le remplacement immediat des seuls ecrans liberes en fin
/// de video, sans faire tourner les autres ecrans en avance.
pub(crate) fn ecrans_du_lot(
    n: usize,
    ecrans_video: &std::collections::HashSet<usize>,
    restrict: Option<&[usize]>,
) -> Vec<usize> {
    (0..n)
        .filter(|i| !ecrans_video.contains(i))
        .filter(|i| restrict.is_none_or(|r| r.contains(i)))
        .collect()
}

/// Planifie un lot d'images/videos pour un ensemble d'ecrans.
///
/// Pour chaque ecran de `screens`, appelle `draw(slots_restants > 0)` UNE
/// seule fois : le booleen indique a la source si une video est acceptable
/// pour cet ecran. Si le resultat est `Some(chemin)`, le chemin est ajoute
/// au lot pour cet ecran (et `slots_restants` est decremente si c'est une
/// video) ; si le resultat est `None`, on passe simplement a l'ecran suivant
/// sans rien ajouter au lot (lot partiel).
///
/// `slots_video` indique le nombre de videos simultanees autorisees dans ce lot.
/// 0 = aucune video acceptee ; N = au plus N videos acceptees.
///
/// Le filtrage des elements refuses (videos sans slot disponible) se fait
/// desormais entierement du cote de la source injectee via `draw` (voir
/// `Playlist::next_matching`) : aucun element n'est ni consomme ni duplique
/// par cette fonction, il n'y a donc plus de garde-fou de tentatives a ce
/// niveau.
///
/// Renvoie un Vec de (index_ecran, chemin). L'index correspond a l'element de
/// `screens`, pas a la position dans le lot.
pub(crate) fn plan_batch(
    draw: &mut dyn FnMut(bool) -> Option<PathBuf>,
    is_video: &dyn Fn(&Path) -> bool,
    screens: &[usize],
    slots_video: usize,
) -> Vec<(usize, PathBuf)> {
    let mut lot: Vec<(usize, PathBuf)> = Vec::new();
    let mut slots_restants = slots_video;

    for &ecran in screens {
        let Some(chemin) = draw(slots_restants > 0) else {
            // Source epuisee (ou rien d'acceptable) pour cet ecran.
            continue;
        };
        if is_video(&chemin) {
            slots_restants = slots_restants.saturating_sub(1);
        }
        lot.push((ecran, chemin));
    }
    lot
}

/// Tire un chemin existant en ecartant silencieusement les chemins disparus.
///
/// Appelle `draw()` jusqu'a `max` fois. Pour chaque chemin tire, si `existe(chemin)`
/// est vrai, il est renvoye immediatement. Sinon, `disparu(chemin)` est appele (trace
/// de diagnostic) et le tirage continue avec le chemin suivant. Le chemin disparu est
/// simplement abandonne : il n'est ni remis en fin de playlist, ni marque illisible.
///
/// Renvoie None si `draw()` s'epuise (renvoie None) ou si `max` tentatives ont ete
/// consommees sans trouver de chemin existant.
///
/// Fonction pure (testable) : l'acces disque reel est injecte via `existe`.
pub(crate) fn tirer_existant(
    draw: &mut dyn FnMut() -> Option<PathBuf>,
    existe: &dyn Fn(&Path) -> bool,
    disparu: &mut dyn FnMut(&Path),
    max: usize,
) -> Option<PathBuf> {
    for _ in 0..max {
        let chemin = draw()?;
        if existe(&chemin) {
            return Some(chemin);
        }
        disparu(&chemin);
    }
    None
}

/// Choisit une image DEJA VUE a recycler pour un ecran affame (stock non-video
/// epuise pendant qu'une video longue tourne ailleurs).
///
/// Contrairement au tirage normal (playlist, images jamais vues), ce recyclage
/// ne consomme rien : il ne touche ni au tirage ni au curseur de la playlist,
/// il se contente de reposer une image deja affichee par le passe pour eviter
/// que l'ecran ne reste au noir en attendant la fin de la video.
///
/// Retient parmi `candidats` les chemins qui ne sont PAS des videos (selon
/// `est_video`) et qui ne figurent PAS dans `exclues` (comparaison par
/// chemin, typiquement ce qui est deja affiche sur les autres ecrans dans le
/// meme lot). Si la liste retenue est vide, renvoie `None`. Sinon, `choisir`
/// est appele avec le nombre de retenus pour obtenir un index ; cet index est
/// ramene dans les bornes par modulo (plutot que par clamp) pour rester
/// deterministe et exploitable meme si `choisir` renvoie une valeur >= au
/// nombre de retenus.
///
/// Fonction pure (testable) : le hasard et le predicat video sont injectes.
pub(crate) fn image_recyclable(
    candidats: &[PathBuf],
    exclues: &[PathBuf],
    est_video: &dyn Fn(&Path) -> bool,
    choisir: &mut dyn FnMut(usize) -> usize,
) -> Option<PathBuf> {
    let retenus: Vec<&PathBuf> = candidats
        .iter()
        .filter(|c| !est_video(c) && !exclues.iter().any(|e| e == *c))
        .collect();
    if retenus.is_empty() {
        return None;
    }
    let idx = choisir(retenus.len()) % retenus.len();
    Some(retenus[idx].clone())
}

/// Renvoie les paires (index_ecran, chemin) des entrees NON vides de `previous`.
///
/// Convention : un chemin vide (as_os_str().is_empty()) marque un ecran au noir ;
/// ces ecrans sont exclus du lot renvoye car il n'y a rien a re-appliquer.
pub(crate) fn lot_precedent(previous: &[PathBuf]) -> Vec<(usize, PathBuf)> {
    previous
        .iter()
        .enumerate()
        .filter(|(_, p)| !p.as_os_str().is_empty())
        .map(|(i, p)| (i, p.clone()))
        .collect()
}

/// Paires (index_ecran, chemin) lues dans `historique` a `recul_index`.
///
/// `historique[ecran][0]` est le plus recent (convention `pousser_historique`).
/// Un ecran sans entree a cet index, ou dont le chemin est vide (ecran noir),
/// est omis. Si tous les ecrans sont omis, le vecteur est vide.
pub(crate) fn lot_depuis_historique(
    historique: &[Vec<PathBuf>],
    recul_index: usize,
) -> Vec<(usize, PathBuf)> {
    let previous: Vec<PathBuf> = historique
        .iter()
        .map(|pile| pile.get(recul_index).cloned().unwrap_or_default())
        .collect();
    lot_precedent(&previous)
}

#[cfg(test)]
mod ecrans_du_lot_tests {
    use super::ecrans_du_lot;
    use std::collections::HashSet;

    #[test]
    fn sans_restriction_exclut_seulement_les_ecrans_video() {
        let ecrans_video: HashSet<usize> = [1].into_iter().collect();
        assert_eq!(ecrans_du_lot(3, &ecrans_video, None), vec![0, 2]);
    }

    #[test]
    fn restriction_limite_aux_ecrans_demandes() {
        // Remplacement immediat en fin de video : seul l'ecran libere (2) est
        // servi, les autres ecrans libres attendent leur tick.
        let ecrans_video: HashSet<usize> = HashSet::new();
        assert_eq!(ecrans_du_lot(3, &ecrans_video, Some(&[2])), vec![2]);
    }

    #[test]
    fn restriction_et_ecrans_video_se_combinent() {
        // Un ecran demande mais encore occupe par une video n'est pas servi.
        let ecrans_video: HashSet<usize> = [1].into_iter().collect();
        assert_eq!(ecrans_du_lot(3, &ecrans_video, Some(&[1, 2])), vec![2]);
    }

    #[test]
    fn restriction_hors_bornes_est_ignoree() {
        let ecrans_video: HashSet<usize> = HashSet::new();
        assert_eq!(
            ecrans_du_lot(2, &ecrans_video, Some(&[5])),
            Vec::<usize>::new()
        );
    }
}

#[cfg(test)]
mod plan_batch_tests {
    use super::plan_batch;
    use crate::scanner::Playlist;
    use std::path::{Path, PathBuf};

    fn img(name: &str) -> PathBuf {
        PathBuf::from(format!("{name}.jpg"))
    }
    fn vid(name: &str) -> PathBuf {
        PathBuf::from(format!("{name}.mp4"))
    }
    fn is_v(p: &Path) -> bool {
        p.extension().and_then(|e| e.to_str()) == Some("mp4")
    }

    /// Construit une closure `draw` adossee a une vraie `Playlist`, comme le
    /// fait l'appelant reel (`app_media::apply_batch_on`). Le predicat n'
    /// accepte une video que si `accepte_video` (passe par `plan_batch`) est vrai.
    fn draw_depuis(pl: &mut Playlist) -> impl FnMut(bool) -> Option<PathBuf> + '_ {
        move |accepte_video: bool| {
            let predicat = |p: &Path| accepte_video || !is_v(p);
            pl.next_matching(&predicat)
        }
    }

    #[test]
    fn lot_d_images_pures_passe_normalement() {
        let mut pl = Playlist::new_ordonnee(vec![img("a"), img("b"), img("c")]);
        let mut draw = draw_depuis(&mut pl);
        let lot = plan_batch(&mut draw, &is_v, &[0, 1, 2], 1);
        assert_eq!(lot.len(), 3);
    }

    #[test]
    fn une_seule_video_acceptee_par_lot() {
        // slots_video=1, [video, image, video] -> premiere video sur ecran 0,
        // image sur ecran 1, plus de slot pour l'ecran 2 (v2 reste en attente).
        let mut pl = Playlist::new_ordonnee(vec![vid("v1"), img("a"), vid("v2")]);
        let mut draw = draw_depuis(&mut pl);
        let lot = plan_batch(&mut draw, &is_v, &[0, 1, 2], 1);
        assert_eq!(lot.len(), 2); // lot partiel : ecran 2 sans media disponible
        assert_eq!(lot[0], (0, vid("v1")));
        assert_eq!(lot[1], (1, img("a")));
        drop(draw);
        // v2 n'a pas ete perdue : elle reste dans la playlist.
        assert_eq!(pl.len(), 3);
    }

    #[test]
    fn video_refusee_si_slots_a_zero_ecran_suivant_sans_media() {
        // slots_video=0 : aucune video acceptee ; l'image passe, l'ecran
        // suivant n'a plus rien d'acceptable (seule une video reste).
        let mut pl = Playlist::new_ordonnee(vec![vid("v1"), img("a")]);
        let mut draw = draw_depuis(&mut pl);
        let lot = plan_batch(&mut draw, &is_v, &[0, 1], 0);
        assert_eq!(lot.len(), 1);
        assert_eq!(lot[0], (0, img("a")));
        drop(draw);
        // v1 reste disponible dans la playlist pour un tirage ulterieur.
        assert_eq!(pl.len(), 2);
        assert!(!pl.is_exhausted());
    }

    #[test]
    fn slots_video_zero_avec_source_uniquement_videos_produit_lot_vide_sans_effet_de_bord() {
        let mut pl = Playlist::new_ordonnee(vec![vid("v1"), vid("v2"), vid("v3")]);
        let mut draw = draw_depuis(&mut pl);
        let lot = plan_batch(&mut draw, &is_v, &[0], 0);
        assert!(lot.is_empty());
        drop(draw);
        assert_eq!(pl.len(), 3);
        assert!(!pl.is_exhausted());
    }

    #[test]
    fn slots_video_un_accepte_une_video_puis_plus_aucune_pour_l_ecran_suivant() {
        let mut pl = Playlist::new_ordonnee(vec![vid("v1"), vid("v2")]);
        let mut draw = draw_depuis(&mut pl);
        let lot = plan_batch(&mut draw, &is_v, &[0, 1], 1);
        assert_eq!(lot.len(), 1);
        assert_eq!(lot[0], (0, vid("v1")));
        drop(draw);
        // v2 refusee pour l'ecran 1 : elle reste dans la playlist, non consommee.
        assert_eq!(pl.len(), 2);
        assert!(!pl.is_exhausted());
    }

    #[test]
    fn plan_batch_slots_n_accepte_n_videos() {
        // slots_video=3, source=[v, v, v, img], 3 ecrans -> 3 videos acceptees.
        let mut pl = Playlist::new_ordonnee(vec![vid("v1"), vid("v2"), vid("v3"), img("a")]);
        let mut draw = draw_depuis(&mut pl);
        let lot = plan_batch(&mut draw, &is_v, &[0, 1, 2], 3);
        assert_eq!(lot.len(), 3);
        assert!(lot.iter().all(|(_, p)| is_v(p)));
    }

    #[test]
    fn plan_batch_lot_partiel_a_l_epuisement() {
        // 1 seul chemin, 2 ecrans -> lot de taille 1 (epuisement de draw).
        let mut pl = Playlist::new_ordonnee(vec![img("a")]);
        let mut draw = draw_depuis(&mut pl);
        let lot = plan_batch(&mut draw, &is_v, &[0, 1], 1);
        assert_eq!(lot.len(), 1);
    }

    #[test]
    fn plan_batch_draw_vide_renvoie_lot_vide() {
        let mut pl = Playlist::new_ordonnee(vec![]);
        let mut draw = draw_depuis(&mut pl);
        let lot = plan_batch(&mut draw, &is_v, &[0, 1], 1);
        assert!(lot.is_empty());
    }

    #[test]
    fn plan_batch_screens_vide_renvoie_lot_vide_sans_appeler_draw() {
        let mut pl = Playlist::new_ordonnee(vec![img("a"), vid("v1")]);
        let mut draw = draw_depuis(&mut pl);
        let lot = plan_batch(&mut draw, &is_v, &[], 1);
        assert!(lot.is_empty());
        drop(draw);
        // Aucun ecran demande : rien n'a ete tire de la playlist.
        assert_eq!(pl.len(), 2);
    }

    #[test]
    fn plan_batch_alterne_images_et_videos_selon_les_slots_restants() {
        // slots_video=1, 3 ecrans, source = [video, video, image] :
        // ecran 0 recoit la premiere video (slot consomme), ecran 1 n'a plus
        // de slot mais l'image (encore devant la 2e video une fois celle-ci
        // ecartee) est acceptable, ecran 2 recupere la video restante des que
        // plus aucune image n'est disponible... ici il ne reste que v2, donc
        // ecran 2 ne recoit rien.
        let mut pl = Playlist::new_ordonnee(vec![vid("v1"), vid("v2"), img("a")]);
        let mut draw = draw_depuis(&mut pl);
        let lot = plan_batch(&mut draw, &is_v, &[0, 1, 2], 1);
        assert_eq!(lot.len(), 2);
        assert_eq!(lot[0], (0, vid("v1")));
        assert_eq!(lot[1], (1, img("a")));
        drop(draw);
        // v2 reste disponible, non consommee.
        assert_eq!(pl.len(), 3);
    }
}

#[cfg(test)]
mod tirer_existant_tests {
    use super::tirer_existant;
    use std::path::{Path, PathBuf};

    fn p(name: &str) -> PathBuf {
        PathBuf::from(name)
    }

    #[test]
    fn chemin_existant_renvoye_au_premier_tirage() {
        let chemins = [p("a.jpg")];
        let mut idx = 0usize;
        let mut draw = || {
            let r = chemins.get(idx).cloned();
            idx += 1;
            r
        };
        let existe = |_: &Path| true;
        let mut disparus: Vec<PathBuf> = Vec::new();
        let mut disparu = |c: &Path| disparus.push(c.to_path_buf());

        let resultat = tirer_existant(&mut draw, &existe, &mut disparu, 10);
        assert_eq!(resultat, Some(p("a.jpg")));
        assert!(disparus.is_empty());
    }

    #[test]
    fn chemins_inexistants_sautes_puis_premier_existant_renvoye() {
        let chemins = [p("morte1.jpg"), p("morte2.jpg"), p("vivante.jpg")];
        let mut idx = 0usize;
        let mut draw = || {
            let r = chemins.get(idx).cloned();
            idx += 1;
            r
        };
        let existe = |c: &Path| c == Path::new("vivante.jpg");
        let mut disparus: Vec<PathBuf> = Vec::new();
        let mut disparu = |c: &Path| disparus.push(c.to_path_buf());

        let resultat = tirer_existant(&mut draw, &existe, &mut disparu, 10);
        assert_eq!(resultat, Some(p("vivante.jpg")));
        assert_eq!(disparus, vec![p("morte1.jpg"), p("morte2.jpg")]);
    }

    #[test]
    fn tous_inexistants_renvoie_none_et_draw_epuise() {
        let chemins = [p("morte1.jpg"), p("morte2.jpg")];
        let mut idx = 0usize;
        let mut draw = || {
            let r = chemins.get(idx).cloned();
            idx += 1;
            r
        };
        let existe = |_: &Path| false;
        let mut disparus: Vec<PathBuf> = Vec::new();
        let mut disparu = |c: &Path| disparus.push(c.to_path_buf());

        let resultat = tirer_existant(&mut draw, &existe, &mut disparu, 10);
        assert_eq!(resultat, None);
        assert_eq!(disparus, vec![p("morte1.jpg"), p("morte2.jpg")]);
    }

    #[test]
    fn borne_max_respectee_sur_draw_infini() {
        // draw() renvoie toujours un chemin inexistant : la boucle doit
        // s'arreter apres `max` tentatives, pas boucler indefiniment.
        let mut compte = 0usize;
        let mut draw = || {
            compte += 1;
            Some(p("toujours_absente.jpg"))
        };
        let existe = |_: &Path| false;
        let mut nb_disparus = 0usize;
        let mut disparu = |_: &Path| nb_disparus += 1;

        let resultat = tirer_existant(&mut draw, &existe, &mut disparu, 5);
        assert_eq!(resultat, None);
        assert_eq!(compte, 5);
        assert_eq!(nb_disparus, 5);
    }
}

#[cfg(test)]
mod collection_name_tests {
    use super::collection_name;
    use std::path::{Path, PathBuf};

    #[test]
    fn fichier_directement_sous_un_dossier_configure() {
        let folders = vec![PathBuf::from("C:/wallpapers/nature")];
        let path = Path::new("C:/wallpapers/nature/sunset.png");
        assert_eq!(collection_name(path, &folders), "nature");
    }

    #[test]
    fn fichier_sous_un_sous_dossier_d_un_dossier_configure() {
        // Le sous-dossier "2024/janvier" n'est pas configure ; le dossier
        // racine configure "nature" doit etre retenu.
        let folders = vec![PathBuf::from("C:/wallpapers/nature")];
        let path = Path::new("C:/wallpapers/nature/2024/janvier/snow.jpg");
        assert_eq!(collection_name(path, &folders), "nature");
    }

    #[test]
    fn fichier_hors_de_tout_dossier_configure_repli_sur_parent_immediat() {
        let folders = vec![PathBuf::from("C:/wallpapers/nature")];
        let path = Path::new("C:/other/archive/file.png");
        assert_eq!(collection_name(path, &folders), "archive");
    }

    #[test]
    fn ambiguite_le_plus_specifique_gagne() {
        let folders = vec![
            PathBuf::from("C:/wallpapers"),
            PathBuf::from("C:/wallpapers/nature"),
        ];
        let path = Path::new("C:/wallpapers/nature/2024/snow.jpg");
        assert_eq!(collection_name(path, &folders), "nature");
    }

    #[test]
    fn aucun_dossier_configure_et_aucun_parent_chaine_vide() {
        let folders: Vec<PathBuf> = Vec::new();
        let path = Path::new("file.png");
        assert_eq!(collection_name(path, &folders), "");
    }
}

#[cfg(test)]
mod review_label_tests {
    use super::review_label;
    use crate::i18n::Lang;
    use std::path::{Path, PathBuf};

    #[test]
    fn label_image_sous_dossier_configure() {
        let folders = vec![PathBuf::from("C:/wallpapers/nature")];
        let path = Path::new("C:/wallpapers/nature/fond.jpg");
        let label = review_label(0, path, &folders, Lang::Fr);
        assert_eq!(label, "Écran 1 -- nature");
    }

    #[test]
    fn label_video_avec_prefixe() {
        let folders = vec![PathBuf::from("C:/wallpapers/nature")];
        let path = Path::new("C:/wallpapers/nature/clip.mp4");
        let label = review_label(1, path, &folders, Lang::Fr);
        assert_eq!(label, "Écran 2 -- [video] nature");
    }

    #[test]
    fn label_hors_dossier_configure_repli_sur_parent() {
        let folders: Vec<PathBuf> = Vec::new();
        let path = Path::new("C:/other/archive/fond.png");
        let label = review_label(0, path, &folders, Lang::Fr);
        assert_eq!(label, "Écran 1 -- archive");
    }

    #[test]
    fn label_chemin_vide_ecran_noir() {
        let folders: Vec<PathBuf> = Vec::new();
        let path = Path::new("");
        let label = review_label(2, path, &folders, Lang::Fr);
        assert_eq!(label, "Écran 3 -- (écran noir)");
    }

    #[test]
    fn label_en_anglais() {
        let folders = vec![PathBuf::from("C:/wallpapers/nature")];
        let path = Path::new("C:/wallpapers/nature/fond.jpg");
        let label = review_label(0, path, &folders, Lang::En);
        assert_eq!(label, "Screen 1 -- nature");
    }
}

#[cfg(test)]
mod format_erreurs_lot_tests {
    use super::format_erreurs_lot;
    use crate::i18n::Lang;

    #[test]
    fn un_seul_echec() {
        assert_eq!(
            format_erreurs_lot(1, "ecran 1 (a.jpg) : disque plein", Lang::Fr),
            "Erreur : ecran 1 (a.jpg) : disque plein"
        );
    }

    #[test]
    fn plusieurs_echecs() {
        assert_eq!(
            format_erreurs_lot(3, "ecran 2 (b.mp4) : mpv introuvable", Lang::Fr),
            "3 écrans en erreur, dernier : ecran 2 (b.mp4) : mpv introuvable"
        );
    }

    #[test]
    fn un_seul_echec_en_anglais() {
        assert_eq!(
            format_erreurs_lot(1, "screen 1 (a.jpg): disk full", Lang::En),
            "Error: screen 1 (a.jpg): disk full"
        );
    }
}

#[cfg(test)]
mod lot_precedent_tests {
    use super::lot_precedent;
    use std::path::PathBuf;

    fn p(s: &str) -> PathBuf {
        PathBuf::from(s)
    }

    #[test]
    fn entrees_vides_filtrees() {
        // [vide, "a.jpg", vide, "b.mp4"] -> [(1, a.jpg), (3, b.mp4)]
        let previous = vec![PathBuf::new(), p("a.jpg"), PathBuf::new(), p("b.mp4")];
        let lot = lot_precedent(&previous);
        assert_eq!(lot.len(), 2);
        assert_eq!(lot[0], (1, p("a.jpg")));
        assert_eq!(lot[1], (3, p("b.mp4")));
    }

    #[test]
    fn tout_vide_renvoie_vec_vide() {
        let previous = vec![PathBuf::new(), PathBuf::new(), PathBuf::new()];
        let lot = lot_precedent(&previous);
        assert!(lot.is_empty());
    }

    #[test]
    fn slice_vide_renvoie_vec_vide() {
        let lot = lot_precedent(&[]);
        assert!(lot.is_empty());
    }
}

#[cfg(test)]
mod lot_depuis_historique_tests {
    use super::lot_depuis_historique;
    use std::path::PathBuf;

    fn p(s: &str) -> PathBuf {
        PathBuf::from(s)
    }

    #[test]
    fn index_zero_lit_la_tete_plus_recent() {
        let hist = vec![vec![p("a.jpg"), p("b.jpg"), p("c.jpg")]];
        assert_eq!(lot_depuis_historique(&hist, 0), vec![(0, p("a.jpg"))]);
    }

    #[test]
    fn cinq_index_donnent_cinq_chemins_du_plus_recent_au_plus_ancien() {
        let hist = vec![vec![
            p("m1.jpg"),
            p("m2.jpg"),
            p("m3.jpg"),
            p("m4.jpg"),
            p("m5.jpg"),
        ]];
        assert_eq!(lot_depuis_historique(&hist, 0), vec![(0, p("m1.jpg"))]);
        assert_eq!(lot_depuis_historique(&hist, 1), vec![(0, p("m2.jpg"))]);
        assert_eq!(lot_depuis_historique(&hist, 2), vec![(0, p("m3.jpg"))]);
        assert_eq!(lot_depuis_historique(&hist, 3), vec![(0, p("m4.jpg"))]);
        assert_eq!(lot_depuis_historique(&hist, 4), vec![(0, p("m5.jpg"))]);
        assert!(lot_depuis_historique(&hist, 5).is_empty());
    }

    #[test]
    fn pile_vide_ou_index_hors_portee_renvoie_vide() {
        assert!(lot_depuis_historique(&[], 0).is_empty());
        assert!(lot_depuis_historique(&[vec![]], 0).is_empty());
        assert!(lot_depuis_historique(&[vec![p("a.jpg")]], 1).is_empty());
    }

    #[test]
    fn chemin_vide_a_l_index_est_saute() {
        let hist = vec![vec![PathBuf::new(), p("b.jpg")]];
        assert!(lot_depuis_historique(&hist, 0).is_empty());
        assert_eq!(lot_depuis_historique(&hist, 1), vec![(0, p("b.jpg"))]);
    }

    #[test]
    fn deux_ecrans_un_index_recule_les_deux() {
        let hist = vec![
            vec![p("a1.jpg"), p("a2.jpg")],
            vec![p("b1.jpg"), p("b2.jpg")],
        ];
        assert_eq!(
            lot_depuis_historique(&hist, 0),
            vec![(0, p("a1.jpg")), (1, p("b1.jpg"))]
        );
        assert_eq!(
            lot_depuis_historique(&hist, 1),
            vec![(0, p("a2.jpg")), (1, p("b2.jpg"))]
        );
    }

    #[test]
    fn ecran_sans_entree_a_cet_index_est_saute() {
        let hist = vec![vec![p("a1.jpg"), p("a2.jpg")], vec![p("b1.jpg")]];
        assert_eq!(
            lot_depuis_historique(&hist, 0),
            vec![(0, p("a1.jpg")), (1, p("b1.jpg"))]
        );
        assert_eq!(lot_depuis_historique(&hist, 1), vec![(0, p("a2.jpg"))]);
        assert!(lot_depuis_historique(&hist, 2).is_empty());
    }
}

#[cfg(test)]
mod indices_ecrans_actifs_tests {
    use super::indices_ecrans_actifs;

    #[test]
    fn tous_connectes() {
        assert_eq!(indices_ecrans_actifs(3, |_| true), vec![0, 1, 2]);
    }

    #[test]
    fn aucun_connecte() {
        assert_eq!(indices_ecrans_actifs(3, |_| false), Vec::<usize>::new());
    }

    #[test]
    fn seul_le_second_connecte() {
        assert_eq!(indices_ecrans_actifs(2, |i| i == 1), vec![1]);
    }

    #[test]
    fn n_zero_renvoie_vec_vide() {
        assert_eq!(indices_ecrans_actifs(0, |_| true), Vec::<usize>::new());
    }
}

#[cfg(test)]
mod image_recyclable_tests {
    use super::image_recyclable;
    use std::path::{Path, PathBuf};

    fn img(name: &str) -> PathBuf {
        PathBuf::from(format!("{name}.jpg"))
    }
    fn vid(name: &str) -> PathBuf {
        PathBuf::from(format!("{name}.mp4"))
    }
    fn is_v(p: &Path) -> bool {
        p.extension().and_then(|e| e.to_str()) == Some("mp4")
    }

    #[test]
    fn ecarte_les_videos() {
        let candidats = vec![img("a"), vid("v1"), img("b")];
        let exclues: Vec<PathBuf> = Vec::new();
        let mut choisir = |n: usize| {
            assert_eq!(n, 2); // seules les 2 images sont retenues
            0
        };
        let resultat = image_recyclable(&candidats, &exclues, &is_v, &mut choisir);
        assert_eq!(resultat, Some(img("a")));
    }

    #[test]
    fn ecarte_les_chemins_exclus() {
        let candidats = vec![img("a"), img("b"), img("c")];
        let exclues = vec![img("b")];
        let mut choisir = |n: usize| {
            assert_eq!(n, 2);
            1
        };
        let resultat = image_recyclable(&candidats, &exclues, &is_v, &mut choisir);
        // Retenus dans l'ordre = [a, c] ; index 1 -> c.
        assert_eq!(resultat, Some(img("c")));
    }

    #[test]
    fn none_quand_tout_est_exclu_ou_video() {
        let candidats = vec![img("a"), vid("v1")];
        let exclues = vec![img("a")];
        let mut choisir = |_: usize| 0;
        let resultat = image_recyclable(&candidats, &exclues, &is_v, &mut choisir);
        assert_eq!(resultat, None);
    }

    #[test]
    fn utilise_bien_l_index_renvoye_par_choisir() {
        let candidats = vec![img("a"), img("b"), img("c")];
        let exclues: Vec<PathBuf> = Vec::new();
        let mut choisir = |_: usize| 2;
        let resultat = image_recyclable(&candidats, &exclues, &is_v, &mut choisir);
        assert_eq!(resultat, Some(img("c")));
    }

    #[test]
    fn index_hors_bornes_ramene_dans_la_plage() {
        let candidats = vec![img("a"), img("b"), img("c")];
        let exclues: Vec<PathBuf> = Vec::new();
        // 5 retenus.len()=3 -> 5 % 3 == 2 -> "c"
        let mut choisir = |_: usize| 5;
        let resultat = image_recyclable(&candidats, &exclues, &is_v, &mut choisir);
        assert_eq!(resultat, Some(img("c")));
    }

    #[test]
    fn la_liste_retenue_conserve_l_ordre_des_candidats() {
        // candidats melangeant videos/exclus/retenus : l'ordre des retenus
        // doit suivre l'ordre d'apparition dans candidats, pas un autre tri.
        let candidats = vec![vid("v1"), img("z"), img("a"), vid("v2"), img("m")];
        let exclues: Vec<PathBuf> = Vec::new();
        // Retenus attendus dans l'ordre : [z, a, m].
        let mut choisir = |n: usize| {
            assert_eq!(n, 3);
            0
        };
        assert_eq!(
            image_recyclable(&candidats, &exclues, &is_v, &mut choisir),
            Some(img("z"))
        );
        let mut choisir1 = |_: usize| 1;
        assert_eq!(
            image_recyclable(&candidats, &exclues, &is_v, &mut choisir1),
            Some(img("a"))
        );
        let mut choisir2 = |_: usize| 2;
        assert_eq!(
            image_recyclable(&candidats, &exclues, &is_v, &mut choisir2),
            Some(img("m"))
        );
    }
}

#[cfg(test)]
mod format_duration_tests {
    use super::format_duration;

    #[test]
    fn zero_seconde() {
        assert_eq!(format_duration(0), "0:00");
    }

    #[test]
    fn cinquante_neuf_secondes() {
        assert_eq!(format_duration(59), "0:59");
    }

    #[test]
    fn douze_minutes_trente_quatre() {
        assert_eq!(format_duration(754), "12:34");
    }

    #[test]
    fn exactement_une_heure() {
        assert_eq!(format_duration(3600), "1:00:00");
    }

    #[test]
    fn une_heure_vingt_trois_quarante_cinq() {
        assert_eq!(format_duration(5025), "1:23:45");
    }
}

#[cfg(test)]
mod cycle_epuise_tests {
    use super::{cycle_epuise, RotationStatus};

    #[test]
    fn all_seen_hors_favoris_epuise_le_cycle() {
        assert!(cycle_epuise(RotationStatus::AllSeen, false));
    }

    #[test]
    fn all_seen_en_favoris_n_epuise_pas_le_cycle() {
        assert!(!cycle_epuise(RotationStatus::AllSeen, true));
    }

    #[test]
    fn no_images_n_epuise_pas_le_cycle() {
        assert!(!cycle_epuise(RotationStatus::NoImages, false));
        assert!(!cycle_epuise(RotationStatus::NoImages, true));
    }

    #[test]
    fn remaining_n_epuise_pas_le_cycle() {
        assert!(!cycle_epuise(RotationStatus::Remaining(3), false));
        assert!(!cycle_epuise(RotationStatus::Remaining(3), true));
    }
}
