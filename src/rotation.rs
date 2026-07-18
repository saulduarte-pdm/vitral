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
/// Format : "Ecran N -- [video] <collection>" si c'est une video,
///          "Ecran N -- <collection>" sinon. La collection est resolue via
/// `collection_name` a partir des dossiers configures. Libelle compose par
/// segments traduits (prefixe "Ecran"/"Screen", suffixe "(écran noir)"/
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
/// Pour chaque ecran, tire un chemin via `draw()` :
/// - Si le chemin est une video et que `slots_restants == 0`, le chemin est
///   differe via `defer()` et on tente le tirage suivant pour cet ecran.
/// - Sinon, le chemin est accepte et ajoute au lot. Si c'est une video,
///   `slots_restants` est decremente.
///
/// `slots_video` indique le nombre de videos simultanees autorisees dans ce lot.
/// 0 = aucune video acceptee ; N = au plus N videos acceptees.
///
/// Garde-fou contre la boucle infinie : pour chaque ecran, le nombre de
/// tentatives est borne. Si tous les elements disponibles pour un ecran sont
/// des videos differees, on passe a l'ecran suivant avec un lot partiel. Ce
/// comportement est documente et attendu : le lot peut etre plus petit que
/// `screens.len()`.
///
/// Renvoie un Vec de (index_ecran, chemin). L'index correspond a l'element de
/// `screens`, pas a la position dans le lot.
pub(crate) fn plan_batch(
    draw: &mut dyn FnMut() -> Option<PathBuf>,
    defer: &mut dyn FnMut(PathBuf),
    is_video: &dyn Fn(&Path) -> bool,
    screens: &[usize],
    slots_video: usize,
) -> Vec<(usize, PathBuf)> {
    let mut lot: Vec<(usize, PathBuf)> = Vec::new();
    let mut slots_restants = slots_video;

    for &ecran in screens {
        // Borne : garde-fou conservateur, la boucle s'arrete en pratique bien
        // avant (epuisement de draw()).
        let mut tentatives = 0usize;
        loop {
            tentatives += 1;
            if tentatives > MAX_TENTATIVES_TIRAGE {
                // Garde-fou : trop de tentatives, on abandonne cet ecran.
                break;
            }
            let Some(chemin) = draw() else {
                // Source epuisee pour cet ecran.
                break;
            };
            if is_video(&chemin) && slots_restants == 0 {
                // Video refusee : differee pour un cycle ulterieur.
                defer(chemin);
                continue;
            }
            if is_video(&chemin) {
                slots_restants -= 1;
            }
            lot.push((ecran, chemin));
            break;
        }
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
    use std::path::{Path, PathBuf};

    fn img(name: &str) -> PathBuf {
        PathBuf::from(format!("{name}.jpg"))
    }
    fn vid(name: &str) -> PathBuf {
        PathBuf::from(format!("{name}.mp4"))
    }

    #[test]
    fn lot_d_images_pures_passe_normalement() {
        let chemins = vec![img("a"), img("b"), img("c")];
        let mut idx = 0usize;
        let chemins_clone = chemins.clone();
        let mut draw = || {
            if idx < chemins_clone.len() {
                let p = chemins_clone[idx].clone();
                idx += 1;
                Some(p)
            } else {
                None
            }
        };
        let mut differes: Vec<PathBuf> = Vec::new();
        let mut defer = |p: PathBuf| differes.push(p);
        let is_video = |p: &Path| p.extension().and_then(|e| e.to_str()) == Some("mp4");

        let lot = plan_batch(&mut draw, &mut defer, &is_video, &[0, 1, 2], 1);
        assert_eq!(lot.len(), 3);
        assert!(differes.is_empty());
    }

    #[test]
    fn une_seule_video_acceptee_par_lot() {
        // slots_video=1, [video, image, video] -> seule la premiere video est acceptee, la seconde est differee.
        let chemins = vec![vid("v1"), img("a"), vid("v2")];
        let mut idx = 0usize;
        let chemins_clone = chemins.clone();
        let mut draw = || {
            if idx < chemins_clone.len() {
                let p = chemins_clone[idx].clone();
                idx += 1;
                Some(p)
            } else {
                None
            }
        };
        let mut differes: Vec<PathBuf> = Vec::new();
        let mut defer = |p: PathBuf| differes.push(p);
        let is_video = |p: &Path| p.extension().and_then(|e| e.to_str()) == Some("mp4");

        let lot = plan_batch(&mut draw, &mut defer, &is_video, &[0, 1, 2], 1);
        // v1 sur ecran 0, a sur ecran 1, v2 differee -> tirage suivant sur ecran 2 = None
        assert_eq!(lot.len(), 2); // lot partiel : ecran 2 sans image disponible
        assert_eq!(lot[0].1, vid("v1"));
        assert_eq!(lot[1].1, img("a"));
        assert_eq!(differes.len(), 1);
        assert_eq!(differes[0], vid("v2"));
    }

    #[test]
    fn video_differee_si_slots_a_zero() {
        // slots_video=0 : toutes les videos sont differees, images passent.
        let chemins = vec![vid("v1"), img("a")];
        let mut idx = 0usize;
        let chemins_clone = chemins.clone();
        let mut draw = || {
            if idx < chemins_clone.len() {
                let p = chemins_clone[idx].clone();
                idx += 1;
                Some(p)
            } else {
                None
            }
        };
        let mut differes: Vec<PathBuf> = Vec::new();
        let mut defer = |p: PathBuf| differes.push(p);
        let is_video = |p: &Path| p.extension().and_then(|e| e.to_str()) == Some("mp4");

        let lot = plan_batch(&mut draw, &mut defer, &is_video, &[0, 1], 0);
        // v1 differee, a acceptee pour l'ecran 0 ; le tirage pour l'ecran 1
        // renvoie None -> lot partiel de taille 1.
        assert_eq!(lot.len(), 1);
        assert_eq!(lot[0].0, 0);
        assert_eq!(lot[0].1, img("a"));
        assert_eq!(differes.len(), 1);
        assert_eq!(differes[0], vid("v1"));
    }

    #[test]
    fn pas_de_boucle_infinie_si_que_des_videos_et_slots_a_zero() {
        // Si tous les chemins restants sont des videos et slots_video=0,
        // plan_batch doit renvoyer un lot vide sans boucler indefiniment.
        let chemins = vec![vid("v1"), vid("v2"), vid("v3")];
        let mut idx = 0usize;
        let chemins_clone = chemins.clone();
        let mut draw = || {
            if idx < chemins_clone.len() {
                let p = chemins_clone[idx].clone();
                idx += 1;
                Some(p)
            } else {
                None
            }
        };
        let mut differes: Vec<PathBuf> = Vec::new();
        let mut defer = |p: PathBuf| differes.push(p);
        let is_video = |p: &Path| p.extension().and_then(|e| e.to_str()) == Some("mp4");

        let lot = plan_batch(&mut draw, &mut defer, &is_video, &[0], 0);
        assert!(lot.is_empty());
        // Les trois videos ont ete tirees puis differees (push_back sera appele
        // par l'appelant APRES plan_batch, donc elles ne sont pas retirables dans
        // ce meme appel) ; la boucle s'arrete proprement sur draw() -> None.
        assert_eq!(differes.len(), 3);
    }

    #[test]
    fn plan_batch_slots_0_differe_les_videos() {
        // slots_video=0 : toute video est differee, les images passent.
        let chemins = vec![vid("v1"), img("a")];
        let mut idx = 0usize;
        let c = chemins.clone();
        let mut draw = || {
            if idx < c.len() {
                let p = c[idx].clone();
                idx += 1;
                Some(p)
            } else {
                None
            }
        };
        let mut differes: Vec<PathBuf> = Vec::new();
        let mut defer = |p: PathBuf| differes.push(p);
        let is_v = |p: &Path| p.extension().and_then(|e| e.to_str()) == Some("mp4");

        let lot = plan_batch(&mut draw, &mut defer, &is_v, &[0, 1], 0);
        // v1 differee, a acceptee sur ecran 0, ecran 1 sans media -> lot partiel
        assert_eq!(lot.len(), 1);
        assert_eq!(lot[0].1, img("a"));
        assert_eq!(differes.len(), 1);
        assert_eq!(differes[0], vid("v1"));
    }

    #[test]
    fn plan_batch_slots_1_accepte_une_video() {
        // slots_video=1, source=[video, image], 2 ecrans.
        let chemins = vec![vid("v1"), img("a")];
        let mut idx = 0usize;
        let c = chemins.clone();
        let mut draw = || {
            if idx < c.len() {
                let p = c[idx].clone();
                idx += 1;
                Some(p)
            } else {
                None
            }
        };
        let mut differes: Vec<PathBuf> = Vec::new();
        let mut defer = |p: PathBuf| differes.push(p);
        let is_v = |p: &Path| p.extension().and_then(|e| e.to_str()) == Some("mp4");

        let lot = plan_batch(&mut draw, &mut defer, &is_v, &[0, 1], 1);
        assert_eq!(lot.len(), 2);
        assert_eq!(lot[0].1, vid("v1"));
        assert_eq!(lot[1].1, img("a"));
        assert!(differes.is_empty());
    }

    #[test]
    fn plan_batch_slots_n_accepte_n_videos() {
        // slots_video=3, source=[v, v, v, img], 3 ecrans -> 3 videos acceptees.
        let chemins = vec![vid("v1"), vid("v2"), vid("v3"), img("a")];
        let mut idx = 0usize;
        let c = chemins.clone();
        let mut draw = || {
            if idx < c.len() {
                let p = c[idx].clone();
                idx += 1;
                Some(p)
            } else {
                None
            }
        };
        let mut differes: Vec<PathBuf> = Vec::new();
        let mut defer = |p: PathBuf| differes.push(p);
        let is_v = |p: &Path| p.extension().and_then(|e| e.to_str()) == Some("mp4");

        let lot = plan_batch(&mut draw, &mut defer, &is_v, &[0, 1, 2], 3);
        assert_eq!(lot.len(), 3);
        assert!(lot
            .iter()
            .all(|(_, p)| p.extension().and_then(|e| e.to_str()) == Some("mp4")));
        assert!(differes.is_empty());
    }

    #[test]
    fn plan_batch_slots_epuises_differe_surplus() {
        // slots_video=1, source=[v, v], 2 ecrans -> premiere video acceptee,
        // deuxieme differee, lot partiel de taille 1.
        let chemins = vec![vid("v1"), vid("v2")];
        let mut idx = 0usize;
        let c = chemins.clone();
        let mut draw = || {
            if idx < c.len() {
                let p = c[idx].clone();
                idx += 1;
                Some(p)
            } else {
                None
            }
        };
        let mut differes: Vec<PathBuf> = Vec::new();
        let mut defer = |p: PathBuf| differes.push(p);
        let is_v = |p: &Path| p.extension().and_then(|e| e.to_str()) == Some("mp4");

        let lot = plan_batch(&mut draw, &mut defer, &is_v, &[0, 1], 1);
        assert_eq!(lot.len(), 1);
        assert_eq!(lot[0].1, vid("v1"));
        assert_eq!(differes.len(), 1);
        assert_eq!(differes[0], vid("v2"));
    }

    #[test]
    fn plan_batch_lot_partiel_a_l_epuisement() {
        // 1 seul chemin, 2 ecrans -> lot de taille 1 (epuisement de draw).
        let chemins = vec![img("a")];
        let mut idx = 0usize;
        let c = chemins.clone();
        let mut draw = || {
            if idx < c.len() {
                let p = c[idx].clone();
                idx += 1;
                Some(p)
            } else {
                None
            }
        };
        let mut differes: Vec<PathBuf> = Vec::new();
        let mut defer = |p: PathBuf| differes.push(p);
        let is_v = |p: &Path| p.extension().and_then(|e| e.to_str()) == Some("mp4");

        let lot = plan_batch(&mut draw, &mut defer, &is_v, &[0, 1], 1);
        assert_eq!(lot.len(), 1);
    }

    #[test]
    fn plan_batch_draw_vide_renvoie_lot_vide() {
        let mut draw = || None::<PathBuf>;
        let mut differes: Vec<PathBuf> = Vec::new();
        let mut defer = |p: PathBuf| differes.push(p);
        let is_v = |p: &Path| p.extension().and_then(|e| e.to_str()) == Some("mp4");

        let lot = plan_batch(&mut draw, &mut defer, &is_v, &[0, 1], 1);
        assert!(lot.is_empty());
        assert!(differes.is_empty());
    }

    #[test]
    fn lot_partiel_a_l_epuisement() {
        // 1 seul chemin disponible, 3 ecrans demandes -> lot de taille 1.
        let chemins = vec![img("a")];
        let mut idx = 0usize;
        let chemins_clone = chemins.clone();
        let mut draw = || {
            if idx < chemins_clone.len() {
                let p = chemins_clone[idx].clone();
                idx += 1;
                Some(p)
            } else {
                None
            }
        };
        let mut differes: Vec<PathBuf> = Vec::new();
        let mut defer = |p: PathBuf| differes.push(p);
        let is_video = |p: &Path| p.extension().and_then(|e| e.to_str()) == Some("mp4");

        let lot = plan_batch(&mut draw, &mut defer, &is_video, &[0, 1, 2], 1);
        assert_eq!(lot.len(), 1);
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
        assert_eq!(label, "Ecran 1 -- nature");
    }

    #[test]
    fn label_video_avec_prefixe() {
        let folders = vec![PathBuf::from("C:/wallpapers/nature")];
        let path = Path::new("C:/wallpapers/nature/clip.mp4");
        let label = review_label(1, path, &folders, Lang::Fr);
        assert_eq!(label, "Ecran 2 -- [video] nature");
    }

    #[test]
    fn label_hors_dossier_configure_repli_sur_parent() {
        let folders: Vec<PathBuf> = Vec::new();
        let path = Path::new("C:/other/archive/fond.png");
        let label = review_label(0, path, &folders, Lang::Fr);
        assert_eq!(label, "Ecran 1 -- archive");
    }

    #[test]
    fn label_chemin_vide_ecran_noir() {
        let folders: Vec<PathBuf> = Vec::new();
        let path = Path::new("");
        let label = review_label(2, path, &folders, Lang::Fr);
        assert_eq!(label, "Ecran 3 -- (écran noir)");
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
