//! Etape de cycle : quelles ecritures doivent etre chargees sur cette frame.
//!
//! Par defaut l'application ne charge que la fonte de l'ecriture de SA langue
//! (Nirmala 5 Mo pour le hindi, msyh 20 Mo pour le chinois) : rien de tout
//! cela ne doit rester en RAM quand l'interface est en francais.
//!
//! Une seule surface a besoin des six ecritures a la fois : le selecteur de
//! langue de Parametres > General, qui affiche les six endonymes cote a cote.
//! Sans ce chargement elargi, un utilisateur francophone y verrait des carres
//! a la place de हिन्दी et 中文 -- et un utilisateur passe par megarde en hindi
//! ne verrait pas ou revenir. Les fontes sont donc chargees a l'ouverture de
//! cet onglet, et liberees des qu'on le quitte.

use crate::app_interface::OngletParametres;
use crate::App;

/// Vrai si la surface affichee montre les six endonymes cote a cote.
pub(in crate::app_update) fn besoin_toutes_ecritures(
    show_settings: bool,
    onglet: OngletParametres,
) -> bool {
    show_settings && onglet == OngletParametres::General
}

pub(in crate::app_update) fn sync(app: &mut App, ctx: &egui::Context) {
    let besoin = besoin_toutes_ecritures(
        app.interface.show_settings,
        app.interface.onglet_parametres,
    );
    if besoin == app.interface.fontes_toutes_ecritures {
        return;
    }
    if besoin {
        crate::ds::install_fonts_pour(ctx, crate::i18n::Lang::TOUTES);
    } else {
        crate::ds::install_fonts(ctx, app.interface.lang);
    }
    app.interface.fontes_toutes_ecritures = besoin;
    // `set_fonts` ne prend effet qu'a la frame suivante : sans ce repaint, la
    // page resterait affichee avec les carres jusqu'au prochain evenement.
    ctx.request_repaint();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seul_l_onglet_general_ouvert_demande_les_six_ecritures() {
        assert!(besoin_toutes_ecritures(true, OngletParametres::General));
        assert!(!besoin_toutes_ecritures(false, OngletParametres::General));
        for onglet in OngletParametres::TOUTES.iter().copied() {
            if onglet != OngletParametres::General {
                assert!(
                    !besoin_toutes_ecritures(true, onglet),
                    "{onglet:?} ne montre pas le selecteur de langue"
                );
            }
        }
    }
}
