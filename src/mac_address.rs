use crate::{Result, WolError};
use std::fmt;
use std::str::FromStr;

/// Represents a 48-bit MAC (Media Access Control) address.
/// 
/// # Examples
/// 
/// ```
/// use std::str::FromStr;
/// use wakeonlan_rs::MacAddress;
/// 
/// // Parse from colon-separated format
/// let mac = MacAddress::from_str("AA:BB:CC:DD:EE:FF").unwrap();
/// 
/// // Parse from dash-separated format
/// let mac = MacAddress::from_str("AA-BB-CC-DD-EE-FF").unwrap();
/// 
/// // Parse from compact format (no separators)
/// let mac = MacAddress::from_str("AABBCCDDEEFF").unwrap();
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MacAddress([u8; 6]);

impl MacAddress {
    /// Creates a new MAC address from raw bytes.
    /// 
    /// # Arguments
    /// 
    /// * `bytes` - Array of 6 bytes representing the MAC address
    /// 
    /// # Examples
    /// 
    /// ```
    /// use wakeonlan_rs::MacAddress;
    /// 
    /// let mac = MacAddress::new([0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF]);
    /// ```
    pub fn new(bytes: [u8; 6]) -> Self {
        Self(bytes)
    }

    /// Returns the raw bytes of the MAC address.
    pub fn bytes(&self) -> &[u8; 6] {
        &self.0
    }
}

impl MacAddress {
    /// Validates that an octet has the correct length for MAC address format
    fn validate_octet_length(octet: &str, uses_separator: bool) -> Result<()> {
        if uses_separator && octet.len() != 2 {
            return Err(WolError::InvalidMacOctetLength {
                octet: octet.to_string(),
                expected: 2,
                actual: octet.len(),
            });
        }
        Ok(())
    }

    /// Parses a string of octets into bytes
    fn parse_octets(parts: &[&str], uses_separator: bool) -> Result<[u8; 6]> {
        if parts.len() != 6 {
            return Err(WolError::InvalidMacLength { found: parts.len() });
        }

        let mut bytes = [0u8; 6];
        for (i, part) in parts.iter().enumerate() {
            Self::validate_octet_length(part, uses_separator)?;
            
            bytes[i] = u8::from_str_radix(part, 16).map_err(|e| WolError::InvalidMacOctet {
                octet: part.to_string(),
                source: e,
            })?;
        }
        
        Ok(bytes)
    }

    /// Splits MAC address string into parts based on detected format
    fn split_mac_string(s: &str) -> Result<(Vec<&str>, bool)> {
        let s = s.trim();
        
        if s.contains(':') {
            Ok((s.split(':').collect(), true))
        } else if s.contains('-') {
            Ok((s.split('-').collect(), true))
        } else if s.len() == 12 {
            // Compact format without separators
            Ok(((0..6).map(|i| &s[i * 2..i * 2 + 2]).collect(), false))
        } else {
            Err(WolError::InvalidMacAddress {
                address: s.to_string(),
            })
        }
    }
}

impl FromStr for MacAddress {
    type Err = WolError;

    fn from_str(s: &str) -> Result<Self> {
        let (parts, uses_separator) = Self::split_mac_string(s)?;
        let bytes = Self::parse_octets(&parts, uses_separator)?;
        Ok(MacAddress(bytes))
    }
}

impl fmt::Display for MacAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:02X}:{:02X}:{:02X}:{:02X}:{:02X}:{:02X}",
            self.0[0], self.0[1], self.0[2], self.0[3], self.0[4], self.0[5]
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_mac_address_colon() {
        let result = MacAddress::from_str("AA:BB:CC:DD:EE:FF").unwrap();
        assert_eq!(result.bytes(), &[0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF]);
    }

    #[test]
    fn test_parse_mac_address_dash() {
        let result = MacAddress::from_str("AA-BB-CC-DD-EE-FF").unwrap();
        assert_eq!(result.bytes(), &[0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF]);
    }

    #[test]
    fn test_parse_mac_address_no_separator() {
        let result = MacAddress::from_str("AABBCCDDEEFF").unwrap();
        assert_eq!(result.bytes(), &[0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF]);
    }

    #[test]
    fn test_parse_mac_address_lowercase() {
        let result = MacAddress::from_str("aa:bb:cc:dd:ee:ff").unwrap();
        assert_eq!(result.bytes(), &[0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF]);
    }

    #[test]
    fn test_invalid_mac_address() {
        assert!(MacAddress::from_str("AA:BB:CC:DD:EE").is_err());
        assert!(MacAddress::from_str("AA:BB:CC:DD:EE:FF:GG").is_err());
        assert!(MacAddress::from_str("AA:BB:CC:DD:EE:XY").is_err());
        assert!(MacAddress::from_str("AABBCCDDEE").is_err());
    }

    #[test]
    fn test_invalid_octet_length() {
        // Test the exact case from the bug report
        assert!(MacAddress::from_str("04:7c:16:73:f7:5").is_err());
        
        // Single digit at the beginning
        assert!(MacAddress::from_str("4:7c:16:73:f7:05").is_err());
        
        // Single digit in the middle
        assert!(MacAddress::from_str("AA:B:CC:DD:EE:FF").is_err());
        
        // Three digits in an octet
        assert!(MacAddress::from_str("AA:BBB:CC:DD:EE:FF").is_err());
        
        // Test with dash separator
        assert!(MacAddress::from_str("AA-B-CC-DD-EE-FF").is_err());
        assert!(MacAddress::from_str("4-BB-CC-DD-EE-FF").is_err());
        assert!(MacAddress::from_str("AA-BB-CC-DD-E-FF").is_err());
        
        // Mixed invalid lengths
        assert!(MacAddress::from_str("1:2:3:4:5:6").is_err());
    }

    #[test]
    fn test_display_formatting() {
        let mac = MacAddress::new([0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF]);
        assert_eq!(format!("{}", mac), "AA:BB:CC:DD:EE:FF");
    }
}