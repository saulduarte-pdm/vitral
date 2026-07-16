//! Gestion des icones Lucide : installation de la fonte et helpers de libelles.

pub use lucide_icons::Icon;

/// Installe la fonte systeme Segoe UI Variable (ou Segoe UI en repli) en premiere
/// position de la famille Proportional, puis Lucide en fallback icones.
///
/// A appeler une seule fois au demarrage, avant tout rendu. Lucide reste toujours
/// en FIN de liste pour ne pas perturber le rendu texte.
/// Si aucune fonte systeme n'est disponible, les polices egui par defaut restent.
pub fn install_fonts(ctx: &egui::Context) {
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
