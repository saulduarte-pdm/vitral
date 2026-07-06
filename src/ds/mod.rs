//! Design System — règles d'utilisation :
//!
//! 1. Toute nouvelle couleur est déclarée dans `tokens.rs`. Jamais `Color32::from_rgb(...)` inline.
//! 2. Tout pattern widget répété 2+ fois devient une fonction dans `widgets.rs` ou `layouts.rs`.
//! 3. Les helpers sont stateless : pas de `persist()`, pas d'accès à `self`. Ils retournent `Response` ou `bool`.
//! 4. L'import `use crate::ds::*` est réservé aux modules UI. Les modules non-UI n'importent pas `ds`.
//! 5. Les constantes de taille (`WINDOW_MIN_W`, `SCROLL_REVIEW_H`…) sont les seules sources de vérité.

pub mod layouts;
pub mod tokens;
pub mod widgets;

#[allow(unused_imports)]
pub use layouts::*;
#[allow(unused_imports)]
pub use tokens::*;
#[allow(unused_imports)]
pub use widgets::*;
