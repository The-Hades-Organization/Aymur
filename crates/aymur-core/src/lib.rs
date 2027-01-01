//! What the mouse holds and how to change it safely. Knows nothing of the interface.

pub mod backup;
pub mod desk;
pub mod device;
pub mod error;
pub mod lang;
pub mod link;
pub mod memory;
pub mod ops;
pub mod panel;
pub mod sample;
pub mod state;

pub use error::{Error, Result};
