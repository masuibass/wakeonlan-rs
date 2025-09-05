use std::fmt;
use std::net::AddrParseError;

#[derive(Debug)]
pub enum WolError {
    InvalidMacAddress { address: String },
    InvalidMacOctet { octet: String, source: std::num::ParseIntError },
    InvalidMacOctetLength { octet: String, expected: usize, actual: usize },
    InvalidIpAddress { address: String, source: AddrParseError },
    InvalidMacLength { found: usize },
    Network(std::io::Error),
}

impl fmt::Display for WolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WolError::InvalidMacAddress { address } => {
                write!(f, "Invalid MAC address format: {}. Expected: AA:BB:CC:DD:EE:FF", address)
            }
            WolError::InvalidMacOctet { octet, source } => {
                write!(f, "Invalid MAC octet '{}': {}", octet, source)
            }
            WolError::InvalidMacOctetLength { octet, expected, actual } => {
                write!(f, "MAC octet '{}' has invalid length: expected {} hex digits, got {}", 
                        octet, expected, actual)
            }
            WolError::InvalidIpAddress { address, source } => {
                write!(f, "Invalid IP address '{}': {}", address, source)
            }
            WolError::InvalidMacLength { found } => {
                write!(f, "MAC address has {} octets, expected 6", found)
            }
            WolError::Network(e) => write!(f, "Network error: {}", e),
        }
    }
}

impl std::error::Error for WolError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            WolError::InvalidMacOctet { source, .. } => Some(source),
            WolError::InvalidIpAddress { source, .. } => Some(source),
            WolError::Network(e) => Some(e),
            _ => None,
        }
    }
}

impl From<std::io::Error> for WolError {
    fn from(e: std::io::Error) -> Self {
        WolError::Network(e)
    }
}

pub type Result<T> = std::result::Result<T, WolError>;