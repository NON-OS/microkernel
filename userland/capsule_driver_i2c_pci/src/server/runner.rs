use alloc::vec;
use alloc::vec::Vec;

use nonos_libc::{ipc_recv_from, Deadline};

use crate::discover::Found;
use crate::driver::Driver;
use crate::protocol::{
    parse, refused, wipe, E_BAD_OP, E_INVAL, HDR_LEN, IPC_PAYLOAD_MAX, OP_ACPI_HID,
    OP_CONTROLLER_INFO, OP_GPIO_DOORBELL, OP_HEALTHCHECK, OP_PROBE, OP_REFUSE_HID,
    OP_REGISTER_SNAPSHOT, OP_TIMING_INFO, OP_TRANSFER,
};
use crate::server::route::bus_for;
use crate::server::{handlers, respond};
use crate::setup::late_rule::late_rest_ms;

const SERVICE_INBOX: u64 = 0;

/// Serve `buses`, the controllers among `cands` that came up; a first one
/// brought up before any device was declared reads the declarations again,
/// further apart each time, until there are any (setup/late_rule.rs).
pub fn run(mut buses: Vec<Driver>, cands: Vec<Found>) -> ! {
    let mut asks = 0u32;
    let mut due = Deadline::after_ms(late_rest_ms(asks));
    let mut rx = vec![0u8; HDR_LEN + IPC_PAYLOAD_MAX];
    let mut tx = vec![0u8; HDR_LEN + IPC_PAYLOAD_MAX];
    loop {
        if buses.first().is_some_and(|d| d.declared_none) && due.expired() {
            let ended = crate::setup::bind_late(&mut buses, &cands);
            asks = if ended { 0 } else { asks.saturating_add(1) };
            due = Deadline::after_ms(late_rest_ms(asks));
        }
        let mut sender_pid = 0u32;
        let n = ipc_recv_from(SERVICE_INBOX, &mut rx[..], 0, &mut sender_pid, None);
        if !nonos_libc::recv_ready(n) {
            continue;
        }
        // Clamped, so the wipe below covers the request whatever n says.
        let got = (n as usize).min(rx.len());
        let msg = &mut rx[..got];
        if sender_pid != 0 {
            answer(&buses, sender_pid, msg, &mut tx);
        }
        // The request goes once it is handled, a transfer write bytes
        // with it; respond::send wipes each reply.
        wipe(msg);
    }
}

fn answer(buses: &[Driver], sender_pid: u32, msg: &[u8], tx: &mut [u8]) {
    let parsed = parse(msg);
    let Some(((req, body), driver)) = parsed.zip(bus_for(buses, sender_pid)) else {
        let _ = respond::send(sender_pid, &refused(msg), E_INVAL, &[], tx);
        return;
    };
    dispatch(driver, sender_pid, req, body, tx);
}

fn dispatch(
    driver: &Driver,
    sender_pid: u32,
    req: crate::protocol::Request,
    body: &[u8],
    tx: &mut [u8],
) {
    match req.op {
        OP_HEALTHCHECK if body.is_empty() => handlers::health::handle(sender_pid, &req, tx),
        OP_CONTROLLER_INFO if body.is_empty() => {
            handlers::controller::handle(driver, sender_pid, &req, tx)
        }
        OP_REGISTER_SNAPSHOT if body.is_empty() => {
            handlers::snapshot::handle(driver, sender_pid, &req, tx)
        }
        OP_TIMING_INFO if body.is_empty() => handlers::timing::handle(driver, sender_pid, &req, tx),
        OP_TRANSFER => handlers::transfer::handle(driver, sender_pid, &req, body, tx),
        OP_PROBE => handlers::probe::handle(driver, sender_pid, &req, body, tx),
        OP_REFUSE_HID => handlers::refuse_hid::handle(driver, sender_pid, &req, body, tx),
        OP_ACPI_HID if body.is_empty() => handlers::acpi_hid::handle(driver, sender_pid, &req, tx),
        OP_GPIO_DOORBELL if body.is_empty() => {
            handlers::doorbell::handle(driver, sender_pid, &req, tx)
        }
        _ if body.is_empty() => {
            let _ = respond::send(sender_pid, &req, E_BAD_OP, &[], tx);
        }
        _ => {
            let _ = respond::send(sender_pid, &req, E_INVAL, &[], tx);
        }
    }
}
