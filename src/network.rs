use crate::{MacAddress, MagicPacket, Result, WolError};
use std::net::{IpAddr, SocketAddr, UdpSocket};
use std::str::FromStr;

#[derive(Debug, Clone, Copy)]
pub struct NetworkTarget {
    ip: IpAddr,
    port: u16,
}

impl NetworkTarget {
    pub fn new(ip: IpAddr, port: u16) -> Self {
        Self { ip, port }
    }

    pub fn from_str(ip_str: &str, port: u16) -> Result<Self> {
        let ip = IpAddr::from_str(ip_str).map_err(|e| WolError::InvalidIpAddress {
            address: ip_str.to_string(),
            source: e,
        })?;
        Ok(Self::new(ip, port))
    }

    pub fn ip(&self) -> IpAddr {
        self.ip
    }

    pub fn port(&self) -> u16 {
        self.port
    }
}

impl From<NetworkTarget> for SocketAddr {
    fn from(target: NetworkTarget) -> Self {
        SocketAddr::new(target.ip, target.port)
    }
}

pub struct WolSender {
    socket: UdpSocket,
}

impl WolSender {
    pub fn new() -> Result<Self> {
        let socket = UdpSocket::bind("0.0.0.0:0")?;
        socket.set_broadcast(true)?;
        Ok(Self { socket })
    }

    pub fn send_wol(&self, mac: &MacAddress, target: &NetworkTarget) -> Result<()> {
        let packet = MagicPacket::new(mac);
        let addr = SocketAddr::from(*target);
        self.socket.send_to(packet.as_bytes(), addr)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_network_target_from_str() {
        let target = NetworkTarget::from_str("192.168.1.255", 9).unwrap();
        assert_eq!(target.port(), 9);
    }

    #[test]
    fn test_invalid_ip_address() {
        let result = NetworkTarget::from_str("not.an.ip", 9);
        assert!(result.is_err());
    }

    #[test]
    fn test_socket_addr_conversion() {
        let target = NetworkTarget::from_str("127.0.0.1", 9999).unwrap();
        let addr = SocketAddr::from(target);
        assert_eq!(addr.port(), 9999);
    }
}