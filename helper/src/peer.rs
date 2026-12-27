//! Finds which app is on the other end of a loopback TCP connection. TCP has no peer
//! credentials, but the kernel lists the owner of every socket in /proc/net.

use std::{
    fs, io,
    net::{IpAddr, Ipv4Addr, SocketAddr, TcpStream},
};

/// Android's list of installed apps. Only the system can read it.
const PACKAGES: &str = "/data/system/packages.list";

/// The user id that owns the client's end of `stream`.
pub fn uid(stream: &TcpStream) -> io::Result<u32> {
    let (client, server) = (stream.peer_addr()?, stream.local_addr()?);
    // Android apps connect with IPv6 sockets, even to IPv4 addresses.
    ["/proc/net/tcp", "/proc/net/tcp6"]
        .iter()
        .filter_map(|table| fs::read_to_string(table).ok())
        .find_map(|table| find(&table, client, server))
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "unknown client"))
}

/// The user id of an installed app, or `None`. Android assigns a new one when it reinstalls it.
pub fn app_uid(package: &str) -> Option<u32> {
    find_app(&fs::read_to_string(PACKAGES).ok()?, package)
}

/// Each line starts with a package name and its user id.
fn find_app(packages: &str, package: &str) -> Option<u32> {
    packages.lines().find_map(|line| {
        let mut fields = line.split(' ');
        let found = fields.next()? == package;
        found.then(|| fields.next()?.parse().ok()).flatten()
    })
}

/// The owner of the socket from `local` to `remote` in a /proc/net/tcp or tcp6 table.
fn find(table: &str, local: SocketAddr, remote: SocketAddr) -> Option<u32> {
    table.lines().skip(1).find_map(|line| {
        let fields: Vec<&str> = line.split_whitespace().collect();
        let matches = address(fields.get(1)?)? == local && address(fields.get(2)?)? == remote;
        matches.then(|| fields.get(7)?.parse().ok()).flatten()
    })
}

/// Parses `0100007F:13EC`: the address in 32-bit words of host byte order, and the port.
/// IPv6 addresses count only if they hold an IPv4 one.
fn address(text: &str) -> Option<SocketAddr> {
    let (address, port) = text.split_once(':')?;
    let ipv4 = match address.len() {
        8 => address,
        32 => address.strip_prefix("0000000000000000FFFF0000")?,
        _ => return None,
    };
    let ip = Ipv4Addr::from(u32::from_str_radix(ipv4, 16).ok()?.to_ne_bytes());
    Some(SocketAddr::new(
        IpAddr::V4(ip),
        u16::from_str_radix(port, 16).ok()?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    #[test]
    fn finds_the_owner_of_a_connection() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let _client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let (stream, _) = listener.accept().unwrap();
        assert_eq!(uid(&stream).unwrap(), unsafe { libc::getuid() });
    }

    #[test]
    fn finds_an_app() {
        let packages = "org.example.app2 10124 0 /data/user/0/org.example.app2\n\
                        org.example.app 10123 1 /data/user/0/org.example.app\n";
        assert_eq!(find_app(packages, "org.example.app"), Some(10123));
        assert_eq!(find_app(packages, "org.example"), None);
    }

    #[test]
    fn reads_both_tables() {
        let client = "127.0.0.1:43210".parse().unwrap();
        let server = "127.0.0.1:5100".parse().unwrap();
        let ipv4 = "header\n 0: 0100007F:A8CA 0100007F:13EC 01 0:0 00:0 0 10123 0 1\n";
        let ipv6 = "header\n 0: 0000000000000000FFFF00000100007F:A8CA \
                    0000000000000000FFFF00000100007F:13EC 01 0:0 00:0 0 10124 0 1\n";
        assert_eq!(find(ipv4, client, server), Some(10123));
        assert_eq!(find(ipv6, client, server), Some(10124));
        // The server's own end of the connection does not count.
        assert_eq!(find(ipv4, server, client), None);
    }
}
