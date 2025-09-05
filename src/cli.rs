use crate::{MacAddress, NetworkTarget, Result};
use clap::Parser;
use std::str::FromStr;

#[derive(Parser)]
#[command(
    name = "wakeonlan",
    about = "Send Wake-on-LAN magic packet to wake up a computer",
    long_about = "A fast, reliable Wake-on-LAN utility that supports multiple MAC address formats:\n\
                  • Colon-separated: AA:BB:CC:DD:EE:FF\n\
                  • Hyphen-separated: AA-BB-CC-DD-EE-FF\n\
                  • No separator: AABBCCDDEEFF",
    arg_required_else_help = true
)]
pub struct Args {
    /// MAC address of the target computer (e.g., AA:BB:CC:DD:EE:FF or 04:7c:16:73:f7:5b)
    pub mac_address: String,

    /// IP address to send the packet to (default: broadcast)
    #[arg(short, long, default_value = "255.255.255.255")]
    pub ip: String,

    /// UDP port to send the packet to
    #[arg(short, long, default_value = "9")]
    pub port: u16,

    /// Verbose output
    #[arg(short, long)]
    pub verbose: bool,
}

impl Args {
    pub fn parse_args() -> Self {
        Self::parse()
    }

    pub fn parse_mac(&self) -> Result<MacAddress> {
        MacAddress::from_str(&self.mac_address)
    }

    pub fn parse_target(&self) -> Result<NetworkTarget> {
        NetworkTarget::from_str(&self.ip, self.port)
    }
}
