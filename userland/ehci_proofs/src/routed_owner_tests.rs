// NONOS Operating System (AGPL-3.0-or-later)
//! Who may address below a hub (NKA-2026-108): a routed address from a
//! client that holds no slot on the named root port is refused, as is one
//! naming a TT hub another client holds, whatever speed and TT it names;
//! the holder of the hub still reaches the controller.

use crate::model::{call_as, high, rig, Cx, CLIENT};
use crate::server::many::Front;
use crate::wire::ops::*;
use crate::wire::E_PERM;

const OTHER: u32 = CLIENT + 1;

fn routed(slot: u8, port: u8, speed: u8, tt: (u8, u8)) -> Vec<u8> {
    let mut b = vec![slot, port, speed];
    b.extend(0x1u32.to_le_bytes());
    b.extend([tt.0, tt.1]);
    b
}

/// A host whose port 1 and port 2 each hold a hub, the first `CLIENT`.
fn host() -> (Front<Cx>, u8) {
    let mut f: Front<Cx> = Front::new();
    assert!(f.add(rig(vec![high(), high()]).0));
    assert_eq!(call_as(&mut f, CLIENT, OP_PORT_STATUS, &[]).status, 0);
    let h = call_as(&mut f, CLIENT, OP_ENABLE_SLOT, &[]).data[0];
    assert_eq!(call_as(&mut f, CLIENT, OP_ADDRESS_DEVICE, &[h, 1]).status, 0);
    assert_eq!(call_as(&mut f, CLIENT, OP_CONFIGURE_HUB, &[h, 4, 1, 0]).status, 0);
    (f, h)
}

#[test]
fn another_client_cannot_address_below_a_hub_it_does_not_hold() {
    let (mut f, h) = host();
    let t = call_as(&mut f, OTHER, OP_ENABLE_SLOT, &[]).data[0];
    for (speed, tt) in [(3, (0, 0)), (2, (h, 1)), (1, (h, 3)), (3, (0, 9))] {
        assert_eq!(call_as(&mut f, OTHER, OP_ADDRESS_ROUTED, &routed(t, 1, speed, tt)).status, E_PERM, "{speed} {tt:?}");
    }
    for port in [0, 2, 3, 200] {
        assert_eq!(call_as(&mut f, OTHER, OP_ADDRESS_ROUTED, &routed(t, port, 3, (0, 0))).status, E_PERM, "port {port}");
    }
    let c = call_as(&mut f, CLIENT, OP_ENABLE_SLOT, &[]).data[0];
    assert_ne!(call_as(&mut f, CLIENT, OP_ADDRESS_ROUTED, &routed(c, 1, 3, (0, 0))).status, E_PERM);
}

#[test]
fn a_tt_hub_another_client_holds_is_refused() {
    let (mut f, h) = host();
    let o = call_as(&mut f, OTHER, OP_ENABLE_SLOT, &[]).data[0];
    assert_eq!(call_as(&mut f, OTHER, OP_ADDRESS_DEVICE, &[o, 2]).status, 0);
    assert_eq!(call_as(&mut f, OTHER, OP_CONFIGURE_HUB, &[o, 4, 1, 0]).status, 0);
    let t = call_as(&mut f, OTHER, OP_ENABLE_SLOT, &[]).data[0];
    assert_eq!(call_as(&mut f, OTHER, OP_ADDRESS_ROUTED, &routed(t, 2, 1, (h, 1))).status, E_PERM);
    assert_ne!(call_as(&mut f, OTHER, OP_ADDRESS_ROUTED, &routed(t, 2, 1, (o, 1))).status, E_PERM);
}
