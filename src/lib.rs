pub mod cli;
pub mod error;
pub mod mac_address;
pub mod network;
pub mod packet;

pub use error::{Result, WolError};
pub use mac_address::MacAddress;
pub use network::{NetworkTarget, WolSender};
pub use packet::MagicPacket;