//! What SyncBridge knows and does, with no user interface.

mod clip;
pub mod format;
mod phone;
mod transfer;
pub mod user;

pub use clip::Clip;
pub use phone::Phone;
pub use transfer::{Direction, Status, Transfer};
