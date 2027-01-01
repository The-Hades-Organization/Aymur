//! How Aymur looks. Screens use these and write no color or font of their own.

mod controls;
mod icons;
mod type_;

pub use controls::*;
pub use icons::{Icon, icon};
pub use type_::*;

pub use crate::palette::paint;
