//! Gestion des icones Lucide : installation de la fonte et helpers de libelles.

pub use lucide_icons::Icon;

/// Chemins candidats (ordonnes) de la fonte couvrant l'ecriture non latine de
/// `lang`, ou tranche vide si la langue est couverte par la fonte latine
/// (segoe). Match exhaustif sur `Lang` : ajouter une langue non latine (ex.
/// Zh) sans completer ce match provoque une erreur de compilation plutot
/// qu'un oubli silencieux (glyphes en tofu).
pub fn chemins_fonte_non_latine(lang: crate::i18n::Lang) -> &'static [&'static str] {
    match lang {
        crate::i18n::Lang::Hi => &[
            r"C:\Windows\Fonts\Nirmala.ttc",
            r"C:\Windows\Fonts\NirmalaS.ttf",
        ],
        crate::i18n::Lang::Fr
        | crate::i18n::Lang::En
        | crate::i18n::Lang::Pt
        | crate::i18n::Lang::Es => &[],
    }
}

/// Installe la fonte systeme Segoe UI Variable (ou Segoe UI en repli) en premiere
/// position de la famille Proportional, puis (si `lang` en a besoin) la fonte
/// couvrant son ecriture non latine, puis Lucide en fallback icones.
///
/// A appeler au demarrage avant tout rendu, et a nouveau a chaque changement
/// de langue (voir `ui_selecteur_langue`) pour charger/liberer la fonte non
/// latine correspondante. Lucide reste toujours en FIN de liste pour ne pas
/// perturber le rendu texte.
/// Si aucune fonte systeme n'est disponible, les polices egui par defaut restent.
pub fn install_fonts(ctx: &egui::Context, lang: crate::i18n::Lang) {
    let mut fonts = egui::FontDefinitions::default();

    // Tentative de chargement de la police systeme Windows 11 : SegUIVar.ttf d'abord,
    // segoeui.ttf en repli. Aucun panic si les fichiers sont absents.
    let chemins_segoe = [
        r"C:\Windows\Fonts\SegUIVar.ttf",
        r"C:\Windows\Fonts\segoeui.ttf",
    ];
    for chemin in &chemins_segoe {
        if let Ok(bytes) = std::fs::read(chemin) {
            fonts
                .font_data
                .insert("segoe".to_owned(), egui::FontData::from_owned(bytes));
            // Insere en premiere position : priorite maximale, polices egui en repli.
            fonts
                .families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .insert(0, "segoe".to_owned());
            break;
        }
    }

    // Fonte non latine (ex. devanagari pour le hindi) : chargee seulement si la
    // langue courante en a besoin (ces fontes sont lourdes, ex. 19 Mo pour le
    // chinois a venir). Inseree APRES segoe (priorite latine conservee, ex.
    // "Windows" reste en Segoe dans un libelle mixte) mais AVANT les polices
    // egui par defaut et avant lucide (qui doit rester tout en fin). Premier
    // chemin lisible retenu, aucun panic si tous absents (machine sans la
    // fonte : repli silencieux sur le comportement actuel).
    for chemin in chemins_fonte_non_latine(lang) {
        if let Ok(bytes) = std::fs::read(chemin) {
            let mut data = egui::FontData::from_owned(bytes);
            data.index = 0; // necessaire pour une collection .ttc (ex. Nirmala.ttc).
            fonts.font_data.insert("non_latine".to_owned(), data);
            let pos_proportional = fonts
                .families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .iter()
                .position(|nom| nom == "segoe")
                .map_or(0, |i| i + 1);
            fonts
                .families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .insert(pos_proportional, "non_latine".to_owned());
            fonts
                .families
                .entry(egui::FontFamily::Monospace)
                .or_default()
                .push("non_latine".to_owned());
            break;
        }
    }

    // Lucide en fin de liste : icones en fallback pour les glyphes non couverts.
    fonts.font_data.insert(
        "lucide".to_owned(),
        egui::FontData::from_static(lucide_icons::LUCIDE_FONT_BYTES),
    );
    fonts
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default()
        .push("lucide".to_owned());
    fonts
        .families
        .entry(egui::FontFamily::Monospace)
        .or_default()
        .push("lucide".to_owned());

    // Famille d'accent (libelles "Ecran N" / "Theme") : Bahnschrift (DIN moderne,
    // fournie avec Windows 10/11), puis Segoe UI Semibold en repli. La famille
    // reprend ensuite toute la pile Proportional (texte + Lucide) pour que les
    // glyphes non couverts restent rendus.
    let mut famille_accent: Vec<String> = fonts
        .families
        .get(&egui::FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let chemins_accent = [
        r"C:\Windows\Fonts\bahnschrift.ttf",
        r"C:\Windows\Fonts\seguisb.ttf",
    ];
    for chemin in &chemins_accent {
        if let Ok(bytes) = std::fs::read(chemin) {
            fonts
                .font_data
                .insert("accent".to_owned(), egui::FontData::from_owned(bytes));
            famille_accent.insert(0, "accent".to_owned());
            break;
        }
    }
    fonts
        .families
        .insert(egui::FontFamily::Name("accent".into()), famille_accent);
    ctx.set_fonts(fonts);
}

/// Compose un libelle "glyphe texte" pour un bouton avec icone Lucide.
pub fn icon_label(icon: Icon, text: &str) -> String {
    format!("{} {}", char::from(icon), text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Lang;

    #[test]
    fn hindi_a_une_fonte_non_latine_dont_le_premier_chemin_est_nirmala() {
        let chemins = chemins_fonte_non_latine(Lang::Hi);
        assert!(!chemins.is_empty(), "aucun chemin de fonte pour le hindi");
        assert!(
            chemins[0].ends_with("Nirmala.ttc"),
            "premier chemin attendu Nirmala.ttc, obtenu {:?}",
            chemins[0]
        );
    }

    #[test]
    fn langues_latines_n_ont_pas_de_fonte_non_latine() {
        for lang in [Lang::Fr, Lang::En, Lang::Pt, Lang::Es] {
            assert!(
                chemins_fonte_non_latine(lang).is_empty(),
                "{lang:?} ne devrait avoir aucune fonte non latine"
            );
        }
    }

    #[test]
    fn tous_les_chemins_de_fonte_non_latine_sont_des_chemins_absolus_windows() {
        for lang in Lang::TOUTES.iter().copied() {
            for chemin in chemins_fonte_non_latine(lang) {
                assert!(!chemin.is_empty(), "chemin vide pour {lang:?}");
                assert!(
                    chemin.starts_with(r"C:\Windows\Fonts\"),
                    "{lang:?} : chemin non absolu ou hors du dossier Fonts : {chemin:?}"
                );
            }
        }
    }
}
