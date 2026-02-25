pub mod channels;
pub mod github;
pub mod scheduler;

pub use github::{check_for_updates, UpdateInfo};
pub use channels::send_notification;