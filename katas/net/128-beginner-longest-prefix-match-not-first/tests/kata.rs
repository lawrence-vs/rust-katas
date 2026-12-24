use kata_net_128::{Route, lookup, mask};
use std::net::Ipv4Addr;

fn r(a: u8, b: u8, c: u8, d: u8, prefix: u8, next_hop: &'static str) -> Route {
    Route {
        network: Ipv4Addr::new(a, b, c, d),
        prefix,
        next_hop,
    }
}

#[test]
fn longest_prefix_wins_over_first_match() {
    let table = [r(192, 0, 0, 0, 8, "a"), r(192, 168, 1, 0, 24, "b")];
    assert_eq!(lookup(&table, Ipv4Addr::new(192, 168, 1, 33)), Some("b"));
}

#[test]
fn table_order_does_not_matter() {
    let table = [r(192, 168, 1, 0, 24, "b"), r(192, 0, 0, 0, 8, "a")];
    assert_eq!(lookup(&table, Ipv4Addr::new(192, 168, 1, 33)), Some("b"));
    assert_eq!(lookup(&table, Ipv4Addr::new(192, 5, 5, 5)), Some("a"));
}

#[test]
fn mask_of_prefix_0_is_0() {
    assert_eq!(mask(0), 0);
}

#[test]
fn mask_values() {
    assert_eq!(mask(8), 0xFF00_0000);
    assert_eq!(mask(24), 0xFFFF_FF00);
    assert_eq!(mask(32), u32::MAX);
}

#[test]
fn default_route_catches_the_rest() {
    let table = [r(0, 0, 0, 0, 0, "default"), r(10, 0, 0, 0, 8, "a")];
    assert_eq!(lookup(&table, Ipv4Addr::new(10, 1, 2, 3)), Some("a"));
    assert_eq!(lookup(&table, Ipv4Addr::new(8, 8, 8, 8)), Some("default"));
}

#[test]
fn no_route_is_none() {
    let table = [r(10, 0, 0, 0, 8, "a")];
    assert_eq!(lookup(&table, Ipv4Addr::new(192, 168, 1, 33)), None);
}
