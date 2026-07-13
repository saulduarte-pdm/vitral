//! Gestion des icones Lucide : installation de la fonte et helpers de libelles.

pub use lucide_icons::Icon;

/// Installe la fonte Lucide en fallback sur les familles Proportional et Monospace.
///
/// A appeler une seule fois au demarrage, avant tout rendu. La fonte est ajoutee
/// en FIN de liste (push), jamais en tete, pour ne pas perturber la fonte texte.
pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "lucide".to_owned(),
        egui::FontData::from_static(lucide_icons::LUCIDE_FONT_BYTES).into(),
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
    ctx.set_fonts(fonts);
}

/// Compose un libelle "glyphe texte" pour un bouton avec icone Lucide.
pub fn icon_label(icon: Icon, text: &str) -> String {
    format!("{} {}", char::from(icon), text)
}
