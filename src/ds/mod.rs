//! Design System — règles d'utilisation :
//!
//! 1. Toute nouvelle couleur est déclarée dans `tokens.rs` (`instrument.rs` pour Moderne). Jamais `Color32::from_rgb(...)` inline.
//! 2. Tout pattern widget répété 2+ fois devient une fonction dans `widgets.rs` ou `layouts.rs`.
//! 3. Les helpers sont stateless : pas de `persist()`, pas d'accès à `self`. Ils retournent `Response` ou `bool`.
//! 4. L'import `use crate::ds::*` est réservé aux modules UI. Les modules non-UI n'importent pas `ds`.
//! 5. Les constantes de taille (`WINDOW_MIN_W`, `SCROLL_REVIEW_H`…) sont les seules sources de vérité.

pub mod couleurs_moderne;
pub mod icons;
pub mod instrument;
pub mod layouts;
pub mod palette;
pub mod regie;
pub mod tokens;
pub mod widgets;

pub use couleurs_moderne::*;
pub use icons::*;
pub use instrument::*;
pub use layouts::*;
#[allow(unused_imports)]
pub use palette::*;
pub use regie::*;
pub use tokens::*;
pub use widgets::*;
