//! Scan des dossiers et gestion de l'ordre aléatoire sans répétition.
//!
//! Le scan est ponctuel (démarrage / Rafraîchir) et recursif sur option.
//! Seules les entrées de répertoire sont lues ; aucune image n'est ouverte.

use rand::seq::SliceRandom;
use std::path::{Path, PathBuf};

/// Extensions d'images reconnues (comparaison insensible à la casse).
pub const IMAGE_EXTENSIONS: &[&str] = &["jpg", "jpeg", "png", "bmp", "gif", "tiff", "webp"];

/// Extensions video reconnues (comparaison insensible a la casse).
pub const VIDEO_EXTENSIONS: &[&str] = &["mp4", "webm", "mkv", "avi", "mov"];

/// Scanne les dossiers fournis et renvoie la liste des chemins d'images valides.
///
/// Si `recursive` est vrai, le parcours descend dans les sous-dossiers via une
/// pile iterative. Les liens symboliques de repertoire ne sont pas suivis :
/// `DirEntry::file_type` ne traverse pas les liens, donc un repertoire lie a son
/// `is_dir()` faux et n'est jamais empile (pas de boucle ni de reparse point).
///
/// Ne lit que les metadonnees d'entree de repertoire ; n'ouvre jamais les
/// fichiers image. Les dossiers illisibles sont ignores silencieusement.
pub fn scan_folders(folders: &[PathBuf], recursive: bool) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    let mut stack: Vec<PathBuf> = folders.to_vec();
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            let path = entry.path();
            if file_type.is_dir() {
                if recursive {
                    stack.push(path);
                }
            } else if is_media(&path) {
                paths.push(path);
            }
        }
    }
    paths
}

/// Teste si l'extension du fichier correspond à une image supportée.
fn is_image(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| IMAGE_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

/// Teste si l'extension du fichier correspond a une video supportee.
pub fn is_video(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| VIDEO_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

/// Teste si le fichier est un media reconnu (image ou video).
fn is_media(path: &Path) -> bool {
    is_image(path) || is_video(path)
}

/// File d'attente garantissant qu'aucune image ne repasse avant que toutes
/// aient été affichées (shuffle initial + curseur, arrêt à l'épuisement).
pub struct Playlist {
    order: Vec<PathBuf>,
    cursor: usize,
}

impl Playlist {
    /// Construit une playlist mélangée (Fisher-Yates) à partir des chemins fournis.
    pub fn new(mut paths: Vec<PathBuf>) -> Self {
        paths.shuffle(&mut rand::rng());
        Self {
            order: paths,
            cursor: 0,
        }
    }

    /// Construit une playlist SANS melange, dans l'ordre fourni.
    ///
    /// Reservee aux tests (du module `scanner` comme d'autres modules du
    /// crate) qui ont besoin d'un ordre de tirage deterministe pour verifier
    /// precisement le comportement de `next_matching` / `plan_batch`.
    #[cfg(test)]
    pub(crate) fn new_ordonnee(paths: Vec<PathBuf>) -> Self {
        Self {
            order: paths,
            cursor: 0,
        }
    }

    /// Nombre total d'images dans la playlist.
    ///
    /// Conservée pour la cohérence de l'API (paire avec `is_empty`) et la
    /// couverture de test ; non appelée par l'interface graphique.
    #[allow(dead_code)]
    pub fn len(&self) -> usize {
        self.order.len()
    }

    /// Indique si la playlist est vide.
    ///
    /// Conservee pour la coherence de l'API (paire avec `len`) ; appelee
    /// dans les tests et l'UI future.
    #[allow(dead_code)]
    pub fn is_empty(&self) -> bool {
        self.order.is_empty()
    }

    /// Retire toutes les occurrences de `path` de la playlist en préservant la
    /// cohérence du curseur (les éléments déjà passés restent passés).
    ///
    /// Implementation O(n) : on compte d'abord combien d'occurrences de `path`
    /// se trouvent STRICTEMENT avant le curseur, puis on decremente le curseur
    /// d'autant, avant de filtrer le vecteur avec `retain`.
    pub fn remove(&mut self, path: &Path) {
        let occurrences_avant = self.order[..self.cursor.min(self.order.len())]
            .iter()
            .filter(|p| p.as_path() == path)
            .count();
        self.cursor = self.cursor.saturating_sub(occurrences_avant);
        self.order.retain(|p| p.as_path() != path);
    }

    /// Renvoie les prochaines images (une par écran) sans jamais remélanger.
    ///
    /// Avance le curseur d'au plus `count` éléments. Renvoie un lot partiel
    /// (de 1 à `count` éléments) quand il reste moins d'images que d'écrans,
    /// puis `None` une fois la liste épuisée. À l'épuisement, la rotation
    /// s'arrête : aucune image n'est reproposée tant qu'un nouveau cycle n'est
    /// pas relancé (réinitialisation manuelle ou nouvelles images).
    ///
    /// Conservée pour la couverture de test de la mecanique de curseur ;
    /// l'application appelle desormais `next_matching` (tirage filtre par
    /// predicat, sans consommer les elements refuses).
    #[allow(dead_code)]
    pub fn next_batch(&mut self, count: usize) -> Option<Vec<PathBuf>> {
        if self.cursor >= self.order.len() {
            return None;
        }
        let mut batch = Vec::with_capacity(count);
        while batch.len() < count && self.cursor < self.order.len() {
            batch.push(self.order[self.cursor].clone());
            self.cursor += 1;
        }
        Some(batch)
    }

    /// Indique si toutes les images de la playlist ont été tirées (curseur en
    /// bout de liste). Une playlist vide est considérée épuisée.
    pub fn is_exhausted(&self) -> bool {
        self.cursor >= self.order.len()
    }

    /// Cherche a partir du curseur le premier element accepte par `accepte`,
    /// l'echange en position du curseur puis avance le curseur d'un cran.
    ///
    /// Contrairement a `next_batch`, un element refuse n'est ni consomme ni
    /// duplique : il reste apres le curseur, a sa place dans la file, et
    /// redevient tirable des le prochain appel dont le predicat l'accepte.
    /// Si aucun element n'est accepte, renvoie `None` sans modifier ni
    /// `order` ni `cursor` (la playlist reste strictement intacte).
    pub fn next_matching(&mut self, accepte: &dyn Fn(&Path) -> bool) -> Option<PathBuf> {
        let i = (self.cursor..self.order.len()).find(|&i| accepte(&self.order[i]))?;
        self.order.swap(self.cursor, i);
        self.cursor += 1;
        Some(self.order[self.cursor - 1].clone())
    }

    /// Apercoit, SANS RIEN CONSOMMER, les `count` premiers chemins distincts
    /// acceptes par `accepte` a partir du curseur.
    ///
    /// Contrairement a `next_matching`, cette methode ne modifie ni le
    /// curseur ni `order` : elle sert a construire une amorce a persister
    /// (docs/specs/2026-08-16-amorce-persistee-premiers-fonds.md) sans
    /// perturber le tirage reel de la rotation. Renvoie une liste plus
    /// courte (voire vide) si moins de `count` chemins acceptables distincts
    /// restent apres le curseur.
    ///
    /// Non encore appelee hors tests : le calcul de l'amorce (module
    /// `amorce`) l'utilise, mais le cablage dans `App` (ecriture/lecture de
    /// l'amorce a la rotation et au demarrage) est un lot separe.
    #[allow(dead_code)]
    pub(crate) fn apercu(&self, count: usize, accepte: &dyn Fn(&Path) -> bool) -> Vec<PathBuf> {
        let mut vus = std::collections::HashSet::new();
        self.order[self.cursor..]
            .iter()
            .filter(|p| accepte(p) && vus.insert((*p).clone()))
            .take(count)
            .cloned()
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    use std::sync::atomic::{AtomicU32, Ordering};

    /// Crée un dossier temporaire unique et y dépose les fichiers nommés.
    fn make_dir(files: &[&str]) -> PathBuf {
        static COUNTER: AtomicU32 = AtomicU32::new(0);
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("wr_scan_{}_{n}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for f in files {
            std::fs::write(dir.join(f), b"x").unwrap();
        }
        dir
    }

    #[test]
    fn remove_elimine_toutes_les_occurrences_durablement() {
        // Entree avec doublons : toutes les occurrences doivent disparaitre.
        let mut pl = Playlist::new(vec![
            PathBuf::from("a"),
            PathBuf::from("b"),
            PathBuf::from("a"),
            PathBuf::from("c"),
        ]);
        pl.remove(Path::new("a"));
        assert_eq!(pl.len(), 2);
        // Aucun tirage restant n'est "a" (on ne depasse pas la longueur).
        while let Some(batch) = pl.next_batch(1) {
            assert_ne!(batch[0], PathBuf::from("a"));
        }
    }

    #[test]
    fn remove_ajuste_le_curseur() {
        // État déterministe (accès aux champs privés depuis le sous-module test).
        let mut pl = Playlist::new(vec![PathBuf::from("x")]);
        pl.order = ["a", "b", "c", "d"].iter().map(PathBuf::from).collect();
        pl.cursor = 2; // "a" et "b" déjà montrés, prochain = "c"
        pl.remove(Path::new("a")); // index 0 < curseur -> curseur décrémenté
        assert_eq!(
            pl.order,
            vec![PathBuf::from("b"), PathBuf::from("c"), PathBuf::from("d")]
        );
        assert_eq!(pl.cursor, 1); // pointe toujours sur "c"
        assert_eq!(pl.next_batch(1).unwrap(), vec![PathBuf::from("c")]);
    }

    #[test]
    fn remove_absent_ne_change_rien() {
        let mut pl = Playlist::new(vec![PathBuf::from("a"), PathBuf::from("b")]);
        pl.remove(Path::new("zzz"));
        assert_eq!(pl.len(), 2);
    }

    #[test]
    fn remove_occurrences_avant_et_apres_curseur_ajuste_correctement() {
        // Playlist : ["a", "x", "b", "x", "c", "x"]
        // Curseur = 3 (elements 0,1,2 vus ; prochain = index 3 = "x").
        // "x" apparait aux index 1 (avant curseur), 3 (= curseur), 5 (apres curseur).
        // Apres remove("x") : order = ["a", "b", "c"], occurrences avant curseur = 1
        // (index 1 < 3) -> curseur doit passer a 3 - 1 = 2, pointant sur "c".
        let mut pl = Playlist::new(vec![]);
        pl.order = ["a", "x", "b", "x", "c", "x"]
            .iter()
            .map(PathBuf::from)
            .collect();
        pl.cursor = 3;

        pl.remove(Path::new("x"));

        assert_eq!(
            pl.order,
            vec![PathBuf::from("a"), PathBuf::from("b"), PathBuf::from("c")]
        );
        // Le curseur doit pointer sur "c" (index 2).
        assert_eq!(pl.cursor, 2);
        assert_eq!(pl.next_batch(1).unwrap(), vec![PathBuf::from("c")]);
    }

    #[test]
    fn is_image_casse_insensible() {
        assert!(is_image(Path::new("a.PNG")));
        assert!(is_image(Path::new("b.JpG")));
        assert!(is_image(Path::new("c.webp")));
    }

    #[test]
    fn is_image_rejette_non_images_et_sans_extension() {
        assert!(!is_image(Path::new("a.txt")));
        assert!(!is_image(Path::new("b.docx")));
        assert!(!is_image(Path::new("sans_extension")));
    }

    #[test]
    fn scan_filtre_les_images_et_ignore_le_reste() {
        let dir = make_dir(&["a.jpg", "b.PNG", "notes.txt", "archive.zip"]);
        let found = scan_folders(std::slice::from_ref(&dir), false);
        assert_eq!(found.len(), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn scan_ignore_dossier_illisible() {
        let dir = make_dir(&["a.jpg"]);
        let missing = std::env::temp_dir().join("wr_scan_inexistant_xyz_123");
        let _ = std::fs::remove_dir_all(&missing);
        // Un dossier illisible/inexistant est ignoré, les autres sont scannés.
        let found = scan_folders(&[missing, dir.clone()], false);
        assert_eq!(found.len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn scan_recursif_inclut_les_sous_dossiers() {
        let dir = make_dir(&["top.jpg", "notes.txt"]);
        let sub = dir.join("sub");
        std::fs::create_dir_all(&sub).unwrap();
        std::fs::write(sub.join("deep.png"), b"x").unwrap();
        let found = scan_folders(std::slice::from_ref(&dir), true);
        assert_eq!(found.len(), 2); // top.jpg + sub/deep.png
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn scan_non_recursif_ignore_les_sous_dossiers() {
        let dir = make_dir(&["top.jpg"]);
        let sub = dir.join("sub");
        std::fs::create_dir_all(&sub).unwrap();
        std::fs::write(sub.join("deep.png"), b"x").unwrap();
        let found = scan_folders(std::slice::from_ref(&dir), false);
        assert_eq!(found.len(), 1); // seulement top.jpg
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn playlist_vide_renvoie_none() {
        let mut pl = Playlist::new(Vec::new());
        assert!(pl.is_empty());
        assert_eq!(pl.len(), 0);
        assert_eq!(pl.next_batch(2), None);
    }

    #[test]
    fn batch_a_la_taille_du_nombre_d_ecrans_puis_partiel_puis_none() {
        let paths = vec![PathBuf::from("a"), PathBuf::from("b"), PathBuf::from("c")];
        let mut pl = Playlist::new(paths);
        // Premier lot plein.
        assert_eq!(pl.next_batch(3).unwrap().len(), 3);
        // Plus rien : epuise, on renvoie None (pas de remelange).
        assert!(pl.is_exhausted());
        assert_eq!(pl.next_batch(1), None);
    }

    #[test]
    fn aucune_repetition_avant_epuisement() {
        let paths: Vec<PathBuf> = (0..6).map(|i| PathBuf::from(i.to_string())).collect();
        let mut pl = Playlist::new(paths.clone());
        // Un cycle complet, une image à la fois : toutes distinctes.
        let mut seen = Vec::new();
        for _ in 0..paths.len() {
            seen.push(pl.next_batch(1).unwrap().remove(0));
        }
        let unique: HashSet<_> = seen.iter().collect();
        assert_eq!(unique.len(), paths.len());
        let expected: HashSet<_> = paths.iter().collect();
        assert_eq!(unique, expected);
    }

    #[test]
    fn lot_partiel_quand_count_depasse_le_restant() {
        let paths = vec![PathBuf::from("a"), PathBuf::from("b"), PathBuf::from("c")];
        let mut pl = Playlist::new(paths);
        // 2 deja tires, il reste 1 image.
        let _ = pl.next_batch(2).unwrap();
        // Demande de 3, mais une seule reste : lot partiel de taille 1.
        let last = pl.next_batch(3).unwrap();
        assert_eq!(last.len(), 1);
        // Ensuite epuise.
        assert_eq!(pl.next_batch(1), None);
    }

    #[test]
    fn next_matching_renvoie_le_premier_accepte_et_avance_le_curseur_d_un() {
        let mut pl = Playlist::new(vec![]);
        pl.order = ["a", "b", "c"].iter().map(PathBuf::from).collect();
        pl.cursor = 0;
        let trouve = pl.next_matching(&|p| p == Path::new("b"));
        assert_eq!(trouve, Some(PathBuf::from("b")));
        assert_eq!(pl.cursor, 1);
        // "b" a ete echange en tete : la playlist reste [b, a, c] ou [b, c, a]
        // selon la position d'origine ; ici order[0] est desormais "b".
        assert_eq!(pl.order[0], PathBuf::from("b"));
    }

    #[test]
    fn next_matching_saute_les_refuses_sans_les_consommer() {
        // Deux videos puis une image : un predicat qui n'accepte que l'image
        // doit la renvoyer sans perdre les videos, qui restent tirables ensuite.
        let mut pl = Playlist::new(vec![]);
        pl.order = ["v1.mp4", "v2.mp4", "a.jpg"]
            .iter()
            .map(PathBuf::from)
            .collect();
        pl.cursor = 0;
        let est_video = |p: &Path| p.extension().and_then(|e| e.to_str()) == Some("mp4");

        let trouve = pl.next_matching(&|p| !est_video(p));
        assert_eq!(trouve, Some(PathBuf::from("a.jpg")));
        assert_eq!(pl.len(), 3); // rien perdu, rien duplique
        assert_eq!(pl.cursor, 1);

        // Un predicat qui accepte tout doit encore pouvoir renvoyer les deux videos.
        let v1 = pl.next_matching(&|_| true);
        let v2 = pl.next_matching(&|_| true);
        let mut restants = vec![v1.unwrap(), v2.unwrap()];
        restants.sort();
        assert_eq!(
            restants,
            vec![PathBuf::from("v1.mp4"), PathBuf::from("v2.mp4")]
        );
        assert!(pl.is_exhausted());
    }

    #[test]
    fn next_matching_sans_element_acceptable_renvoie_none_et_laisse_la_playlist_intacte() {
        let mut pl = Playlist::new(vec![PathBuf::from("a.mp4"), PathBuf::from("b.mp4")]);
        let len_avant = pl.len();
        let exhausted_avant = pl.is_exhausted();

        let trouve = pl.next_matching(&|p| p.extension().and_then(|e| e.to_str()) == Some("jpg"));

        assert_eq!(trouve, None);
        assert_eq!(pl.len(), len_avant);
        assert_eq!(pl.is_exhausted(), exhausted_avant);
    }

    #[test]
    fn regression_playlist_de_videos_refusees_ne_grossit_pas_et_reste_non_epuisee() {
        // Reproduction du bug : une playlist de videos, sollicitee de nombreuses
        // fois avec un predicat qui les refuse toutes, ne doit ni grossir ni
        // finir "epuisee" (les elements restent simplement apres le curseur).
        let paths: Vec<PathBuf> = (0..10)
            .map(|i| PathBuf::from(format!("v{i}.mp4")))
            .collect();
        let mut pl = Playlist::new(paths);
        let len_avant = pl.len();
        for _ in 0..50 {
            let trouve = pl.next_matching(&|_| false);
            assert_eq!(trouve, None);
        }
        assert_eq!(pl.len(), len_avant);
        assert!(!pl.is_exhausted());
    }

    #[test]
    fn next_matching_sur_playlist_vide_renvoie_none() {
        let mut pl = Playlist::new(Vec::new());
        assert_eq!(pl.next_matching(&|_| true), None);
        assert!(pl.is_empty());
    }

    #[test]
    fn next_matching_repete_finit_par_epuiser_la_playlist_dans_l_ordre() {
        // Un predicat qui accepte tout, appele autant de fois qu'il y a
        // d'elements, doit epuiser la playlist et la laisser epuisee.
        let mut pl = Playlist::new(vec![
            PathBuf::from("a"),
            PathBuf::from("b"),
            PathBuf::from("c"),
        ]);
        let mut vus = Vec::new();
        while let Some(p) = pl.next_matching(&|_| true) {
            vus.push(p);
        }
        assert_eq!(vus.len(), 3);
        assert!(pl.is_exhausted());
        assert_eq!(pl.next_matching(&|_| true), None);
    }

    #[test]
    fn apercu_renvoie_les_n_premiers_acceptes_depuis_le_curseur() {
        let pl = Playlist::new_ordonnee(vec![
            PathBuf::from("a"),
            PathBuf::from("b"),
            PathBuf::from("c"),
            PathBuf::from("d"),
        ]);
        let apercu = pl.apercu(2, &|_| true);
        assert_eq!(apercu, vec![PathBuf::from("a"), PathBuf::from("b")]);
    }

    #[test]
    fn apercu_ignore_ce_qui_est_deja_passe() {
        let mut pl = Playlist::new_ordonnee(vec![
            PathBuf::from("a"),
            PathBuf::from("b"),
            PathBuf::from("c"),
        ]);
        // "a" est tire (curseur avance).
        let tire = pl.next_matching(&|_| true);
        assert_eq!(tire, Some(PathBuf::from("a")));
        let apercu = pl.apercu(2, &|_| true);
        assert_eq!(apercu, vec![PathBuf::from("b"), PathBuf::from("c")]);
    }

    #[test]
    fn apercu_ne_modifie_pas_le_curseur() {
        let mut pl = Playlist::new_ordonnee(vec![
            PathBuf::from("a"),
            PathBuf::from("b"),
            PathBuf::from("c"),
        ]);
        let _ = pl.apercu(5, &|_| true);
        // Le curseur n'a pas bouge : le premier tirage reel reste "a".
        let tire = pl.next_matching(&|_| true);
        assert_eq!(tire, Some(PathBuf::from("a")));
    }

    #[test]
    fn apercu_playlist_epuisee_renvoie_liste_vide() {
        let mut pl = Playlist::new_ordonnee(vec![PathBuf::from("a")]);
        let _ = pl.next_matching(&|_| true);
        assert!(pl.is_exhausted());
        let apercu = pl.apercu(3, &|_| true);
        assert!(apercu.is_empty());
    }

    #[test]
    fn apercu_predicat_qui_refuse_tout_renvoie_liste_vide() {
        let pl = Playlist::new_ordonnee(vec![PathBuf::from("a"), PathBuf::from("b")]);
        let apercu = pl.apercu(2, &|_| false);
        assert!(apercu.is_empty());
    }

    #[test]
    fn apercu_pas_de_doublon_quand_le_meme_chemin_figure_deux_fois() {
        // "a" figure deux fois dans l'ordre : le resultat ne doit contenir
        // qu'une seule occurrence de chaque chemin.
        let pl = Playlist::new_ordonnee(vec![
            PathBuf::from("a"),
            PathBuf::from("a"),
            PathBuf::from("b"),
        ]);
        let apercu = pl.apercu(3, &|_| true);
        assert_eq!(apercu, vec![PathBuf::from("a"), PathBuf::from("b")]);
    }

    #[test]
    fn is_video_reconnait_les_extensions_video() {
        assert!(is_video(Path::new("clip.mp4")));
        assert!(is_video(Path::new("clip.MP4")));
        assert!(is_video(Path::new("clip.webm")));
        assert!(is_video(Path::new("clip.mkv")));
        assert!(is_video(Path::new("clip.avi")));
        assert!(is_video(Path::new("clip.mov")));
        assert!(is_video(Path::new("clip.MoV")));
    }

    #[test]
    fn is_video_rejette_les_images() {
        assert!(!is_video(Path::new("a.jpg")));
        assert!(!is_video(Path::new("b.png")));
        assert!(!is_video(Path::new("c.gif")));
        assert!(!is_video(Path::new("sans_extension")));
    }

    #[test]
    fn scan_ramasse_les_videos() {
        let dir = make_dir(&["a.jpg", "b.mp4", "c.webm", "notes.txt", "archive.zip"]);
        let found = scan_folders(std::slice::from_ref(&dir), false);
        // jpg + mp4 + webm = 3 ; txt et zip exclus
        assert_eq!(found.len(), 3);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
