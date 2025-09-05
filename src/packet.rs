use crate::MacAddress;

/// Wake-on-LAN Magic Packet implementation.
/// 
/// A Magic Packet is a specially formatted network packet used to wake up
/// computers that support Wake-on-LAN (WoL). The packet structure follows
/// the AMD Magic Packet specification.
/// 
/// # Packet Structure
/// 
/// The Magic Packet consists of exactly 102 bytes:
/// 
/// ```text
/// +------------------+------------------------------------------+
/// | Sync Stream (6B) |     Target MAC Address × 16 (96B)       |
/// +------------------+------------------------------------------+
/// | FF FF FF FF FF FF | MAC MAC MAC ... (16 repetitions) ... MAC |
/// +------------------+------------------------------------------+
/// ```
/// 
/// 1. **Synchronization Stream** (6 bytes):
///    - 6 bytes of `0xFF` (all bits set to 1)
///    - Acts as a wake-up signal preamble
/// 
/// 2. **Target MAC Address** (96 bytes):
///    - The target computer's MAC address repeated 16 times
///    - Each repetition is 6 bytes (48 bits)
///    - Total: 16 × 6 = 96 bytes
/// 
/// # Protocol Details
/// 
/// - **Transport**: Usually sent as UDP broadcast to port 7 or 9
/// - **Broadcast Address**: Typically sent to 255.255.255.255 or subnet broadcast
/// - **Port Numbers**: Common ports are 7 (Echo) and 9 (Discard)
/// - **No Response Expected**: WoL is a one-way protocol
/// 
/// # Security Considerations
/// 
/// - **No Authentication**: Basic WoL has no security mechanism
/// - **SecureOn**: Some implementations support a password (6 additional bytes)
/// - **Network Isolation**: Should be restricted to local networks
/// 
/// # Example
/// 
/// ```
/// use wakeonlan_rs::{MacAddress, MagicPacket};
/// use std::str::FromStr;
/// 
/// let mac = MacAddress::from_str("AA:BB:CC:DD:EE:FF").unwrap();
/// let packet = MagicPacket::new(&mac);
/// 
/// // packet.as_bytes() returns the 102-byte Magic Packet
/// assert_eq!(packet.as_bytes().len(), 102);
/// ```
pub struct MagicPacket([u8; 102]);

impl MagicPacket {
    /// Creates a new Magic Packet for the specified MAC address.
    /// 
    /// # Arguments
    /// 
    /// * `mac` - The MAC address of the target computer to wake up
    /// 
    /// # Returns
    /// 
    /// A Magic Packet containing the synchronization stream followed by
    /// 16 repetitions of the target MAC address.
    pub fn new(mac: &MacAddress) -> Self {
        let mut packet = [0u8; 102];

        // Synchronization stream: 6 bytes of 0xFF
        packet[0..6].fill(0xFF);

        // MAC address repeated 16 times
        let mac_bytes = mac.bytes();
        for i in 0..16 {
            let start = 6 + i * 6;
            packet[start..start + 6].copy_from_slice(mac_bytes);
        }

        Self(packet)
    }

    /// Returns the raw bytes of the Magic Packet.
    /// 
    /// The returned slice is always exactly 102 bytes long and can be
    /// sent directly over the network.
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::MacAddress;

    #[test]
    fn test_create_magic_packet() {
        let mac = MacAddress::new([0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF]);
        let packet = MagicPacket::new(&mac);
        let bytes = packet.as_bytes();

        assert_eq!(bytes.len(), 102);

        // Check synchronization stream
        for i in 0..6 {
            assert_eq!(bytes[i], 0xFF);
        }

        // Check MAC address repetition
        for rep in 0..16 {
            for (i, &byte) in mac.bytes().iter().enumerate() {
                assert_eq!(bytes[6 + rep * 6 + i], byte);
            }
        }
    }

    #[test]
    fn test_packet_size() {
        let mac = MacAddress::new([0x00; 6]);
        let packet = MagicPacket::new(&mac);
        assert_eq!(packet.as_bytes().len(), 102);
    }
}