use std::net::Ipv4Addr;

/// One routing table entry: `network/prefix -> next_hop`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Route {
    pub network: Ipv4Addr,
    pub prefix: u8,
    pub next_hop: &'static str,
}

/// The netmask for a prefix length, as a `u32`: /8 is 0xFF00_0000, /0 is 0.
/// CLUE: What does `<<` do in a debug build when the shift amount equals the width of the type?
/// CLUE: For /0, how many bits should the mask keep, and which line gives that answer without shifting by 32?
pub fn mask(prefix: u8) -> u32 {
    u32::MAX << (32 - prefix)
}

/// Whether `addr` falls inside `route`'s network.
pub fn contains(route: &Route, addr: Ipv4Addr) -> bool {
    let m = mask(route.prefix);
    (u32::from(addr) & m) == (u32::from(route.network) & m)
}

/// The next hop for `addr`, or `None` if no route matches.
/// CLUE: When two entries both contain the address, which one is more specific?
/// CLUE: Does the answer change if you reorder the table? Should it?
pub fn lookup(table: &[Route], addr: Ipv4Addr) -> Option<&'static str> {
    table.iter().find(|r| contains(r, addr)).map(|r| r.next_hop)
}
