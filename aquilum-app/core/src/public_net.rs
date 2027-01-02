//! Requests whose address comes from a note may reach only public hosts.
//!
//! Otherwise a note from someone else could make the app call a service on this
//! computer or the local network just by being opened.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

/// Whether an address belongs to this computer or a local network.
pub fn is_local(address: IpAddr) -> bool {
    match address {
        IpAddr::V4(address) => local_v4(address),
        IpAddr::V6(address) => local_v6(address),
    }
}

fn local_v4(address: Ipv4Addr) -> bool {
    let [a, b, ..] = address.octets();
    // 198.18.0.0/15 stays reachable: VPN clients answer DNS from it and carry
    // the connection to the real public host.
    address.is_private()
        || address.is_loopback()
        || address.is_link_local()
        || address.is_multicast()
        || a == 0
        || a >= 240
        || (a == 100 && (64..128).contains(&b))
}

fn local_v6(address: Ipv6Addr) -> bool {
    let parts = address.segments();
    let embedded = |high: u16, low: u16| {
        let [a, b] = high.to_be_bytes();
        let [c, d] = low.to_be_bytes();
        local_v4(Ipv4Addr::new(a, b, c, d))
    };
    address.is_loopback()
        || address.is_unspecified()
        || address.is_multicast()
        || (parts[0] & 0xfe00) == 0xfc00
        || (parts[0] & 0xffc0) == 0xfe80
        || address.to_ipv4_mapped().is_some_and(local_v4)
        // IPv4-compatible, NAT64 and 6to4 addresses carry an IPv4 one.
        || (parts[..6] == [0; 6] && embedded(parts[6], parts[7]))
        || (parts[..6] == [0x64, 0xff9b, 0, 0, 0, 0] && embedded(parts[6], parts[7]))
        || (parts[0] == 0x2002 && embedded(parts[1], parts[2]))
}

/// Keep the public addresses of a resolved host; an error when none is left.
pub fn public_only(addresses: impl IntoIterator<Item = SocketAddr>) -> std::io::Result<Vec<SocketAddr>> {
    let public: Vec<_> = addresses.into_iter().filter(|address| !is_local(address.ip())).collect();
    if public.is_empty() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::PermissionDenied,
            "the host resolves to a local address",
        ));
    }
    Ok(public)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_addresses_are_recognised_in_every_form() {
        for address in [
            "127.0.0.1", "10.1.2.3", "172.16.0.1", "192.168.1.1", "169.254.169.254", "100.64.0.1", "0.0.0.0", "::1", "::",
            "fd00::1", "fe80::1", "::ffff:127.0.0.1", "64:ff9b::7f00:1", "2002:7f00:1::",
        ] {
            assert!(is_local(address.parse().unwrap()), "{address}");
        }
        for address in ["1.1.1.1", "198.18.0.5", "2606:4700:4700::1111"] {
            assert!(!is_local(address.parse().unwrap()), "{address}");
        }
    }

    #[test]
    fn a_host_with_only_local_addresses_is_refused() {
        let address = |text: &str| text.parse::<SocketAddr>().unwrap();
        assert!(public_only([address("127.0.0.1:80")]).is_err());
        assert_eq!(
            public_only([address("127.0.0.1:80"), address("1.1.1.1:80")]).unwrap(),
            [address("1.1.1.1:80")]
        );
    }

    #[test]
    fn a_public_agent_does_not_call_a_local_service() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        listener.set_nonblocking(true).unwrap();
        for host in ["127.0.0.1", "localhost"] {
            let url = format!("http://{host}:{port}/x.png");
            assert!(crate::web_agent::public_agent_for("test", &url).get(&url).call().is_err());
        }
        assert!(listener.accept().is_err(), "the local service was called");
    }
}
