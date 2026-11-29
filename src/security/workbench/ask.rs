// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! Asking the person: one widening at a time, held here in full, shown on
//! the consent strip with a code from the kernel's generator, and approved
//! only by that code typed back on a keyboard the kernel trusts.
//!
//! The asker names the change once, when it asks. What the strip shows is
//! the kernel's own wording of what it holds, and what is applied is what it
//! holds, to the workbench as it stood when asked, so the asker cannot show
//! one change and apply another. The code is never written anywhere but the
//! strip: not to serial, the log tail, or any process.
//!
//! Only the keyboard drivers the kernel spawns type the answer, each known
//! by the `driver.` endpoint its spawn site declares (baked_names.rs), and
//! resolved to its process when the code is shown. While a code is shown
//! their key presses are the kernel's, and every other poster's key events
//! are dropped (rule::answer::route), so the digits reach no capsule and no
//! other poster can submit or decline. The kernel's own scripted injector
//! is not a keyboard, and its keys are dropped with the rest.
//!
//! An ask is void after a minute unanswered, when the person declines, when
//! the answer is wrong, when the asker withdraws it, when a GPU driver takes
//! the screen, and when an approval is not applied within ten seconds. Each
//! of those makes the next ask wait, doubling from a second to five minutes,
//! so a shell cannot ask again and again until the person gives in; an
//! approval applied clears the wait.

use core::sync::atomic::{AtomicBool, AtomicU16, Ordering::SeqCst};
use spin::Mutex;

use super::consent::Consent;
use super::registry::{self, RegistryError};
use super::rule::answer::{self, Entry, Route, Step, EMPTY};
use super::rule::caps::GRANTABLE;
use super::rule::record::{self, Record};
use super::strip::{self, Line};
use crate::kernel_core::init::framebuffer;

/// How long a code stands unanswered.
pub const STANDS_MS: u64 = 60_000;

/// The endpoints of the keyboard drivers whose keys answer a code: PS/2,
/// USB HID, I2C HID, SPI HID and virtio-input, each a wire from a keyboard
/// the person is at.
///
/// Left out on purpose, and to stay out unless the threat model changes:
/// - Bluetooth (driver.bt_usb0). A keyboard paired over the air may be one
///   across the room, or one an attacker paired; the person cannot tell
///   from the code's being typed that they typed it.
/// - The kernel's own posts, poster 0. Its scripted injector posts as the
///   kernel, and so would a synthetic keyboard the kernel forwarded. Where
///   the only keyboard is one of those (Hyper-V's synthetic keyboard, and
///   the VMBus capsule that will carry it) consent is unavailable: it fails
///   closed, as on a screen a display driver holds.
///
/// The processes are resolved when a code is shown and compared by thread
/// group on every key. A driver restarted while a code is shown is a new
/// process the ask does not know: its keys are dropped, and the ask can
/// only lapse. It is never resolved again mid-ask.
const KEYBOARDS: [&str; 5] = [
    "driver.ps2_kbd0",
    "driver.usb_hid0",
    "driver.i2c_hid0",
    "driver.spi_hid0",
    "driver.virtio_input0",
];

/// The most of a host's name the strip shows.
const HOST_SHOWN: usize = 48;

/// A widening, as the asker named it and the person will see it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Widening {
    Create,
    Grant { id: u64, grants: u64 },
    Allow { id: u64, port: u32 },
    Cred { id: u64, host: [u8; 32] },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AskError {
    /// Another ask stands.
    Busy,
    /// An ask was voided recently; try after the wait.
    Wait,
    /// The kernel does not write the screen last, so it cannot show a code
    /// no capsule can read.
    NoTrustedDisplay,
    /// The kernel's generator gave nothing.
    NoEntropy,
    /// The change would be refused if approved: no such workbench, or the
    /// record's own rule refuses it.
    Refused,
    /// No such ask, or not this caller's.
    Unknown,
    /// Still waiting for the person.
    Pending,
    /// The person declined, the answer was wrong, or the ask ran out.
    Declined,
    /// Approved, but the registry refused it when applied.
    Failed(RegistryError),
}

#[derive(Clone, Copy)]
enum Verdict {
    Asking,
    /// Approved; to be applied before this.
    Approved {
        until_ms: u64,
    },
    Declined,
}

struct Pending {
    ticket: u64,
    asker: u32,
    what: Widening,
    /// The workbench's generation when asked; 0 for `Create`.
    generation: u64,
    /// The host's name as the strip shows it, for `Cred`.
    host: [u8; 253],
    host_len: usize,
    code: u32,
    entry: Entry,
    verdict: Verdict,
    until_ms: u64,
}

struct Asks {
    pending: Option<Pending>,
    next_ticket: u64,
    misses: u32,
    not_before_ms: u64,
    /// The keyboard drivers' processes when the last code was shown: theirs
    /// are the only keys that answer it, or that a held mark is kept for.
    keyboards: [u32; KEYBOARDS.len()],
    /// The strip has been shown since the compositor last drew its rows.
    restore: bool,
}

static ASKS: Mutex<Asks> = Mutex::new(Asks {
    pending: None,
    next_ticket: 1,
    misses: 0,
    not_before_ms: 0,
    keyboards: [0; KEYBOARDS.len()],
    restore: false,
});

/// A code is shown. Kept beside the lock so every key event is not made to
/// take it.
static ASKING: AtomicBool = AtomicBool::new(false);
/// Answer keys pressed into the kernel and not yet let go (rule::answer).
static HELD: AtomicU16 = AtomicU16::new(0);

fn now_ms() -> u64 {
    crate::sys::clock::since_boot_ms()
}

/// The processes serving the keyboard endpoints now; 0 for one not served.
fn keyboards() -> [u32; KEYBOARDS.len()] {
    let mut out = [0u32; KEYBOARDS.len()];
    for (slot, name) in out.iter_mut().zip(KEYBOARDS) {
        *slot = crate::services::registry::lookup_service(name).map_or(0, |ep| ep.pid);
    }
    out
}

/// Ask the person for `what` on behalf of `asker`; the ticket to apply or
/// withdraw it with. `host` is the normalised name for a `Cred`, whose hash
/// is in `what`.
pub fn ask(asker: u32, what: Widening, host: &[u8]) -> Result<u64, AskError> {
    let generation = would_take(what).ok_or(AskError::Refused)?;
    // Drawn before the lock: the generator and the service registry take
    // locks of their own.
    let draw = crate::crypto::rng::random_u32_secure().map_err(|_| AskError::NoEntropy)?;
    let code = answer::code_of(draw);
    let boards = keyboards();
    let mut asks = crate::smp::lock_responsive(&ASKS);
    expire(&mut asks);
    if asks.pending.is_some() {
        return Err(AskError::Busy);
    }
    if now_ms() < asks.not_before_ms {
        return Err(AskError::Wait);
    }
    let mut name = [0u8; 253];
    let n = host.len().min(name.len());
    name[..n].copy_from_slice(&host[..n]);
    let ticket = asks.next_ticket;
    let p = Pending {
        ticket,
        asker,
        what,
        generation,
        host: name,
        host_len: n,
        code,
        entry: EMPTY,
        verdict: Verdict::Asking,
        until_ms: now_ms().saturating_add(STANDS_MS),
    };
    // Shown before it stands, and drawn now rather than at the next present,
    // so a compositor that stops presenting cannot hide it; an ask the
    // screen cannot carry is refused, not left waiting for an answer nobody
    // can see.
    let Some(fb) = framebuffer::drawable() else {
        return Err(AskError::NoTrustedDisplay);
    };
    strip::draw(&fb, &describe(&p), p.code, p.entry);
    drop(fb);
    asks.next_ticket = ticket + 1;
    asks.keyboards = boards;
    asks.restore = true;
    asks.pending = Some(p);
    ASKING.store(true, SeqCst);
    Ok(ticket)
}

/// Apply the approved ask `ticket` of `asker`: the id made for a `Create`,
/// 0 for the rest. Anything but an approval leaves the ask as it is, or
/// gone if it is over.
pub fn apply(asker: u32, ticket: u64) -> Result<u64, AskError> {
    let mut asks = crate::smp::lock_responsive(&ASKS);
    expire(&mut asks);
    let Some(p) = asks.pending.as_ref() else {
        return Err(AskError::Unknown);
    };
    if p.ticket != ticket || p.asker != asker {
        return Err(AskError::Unknown);
    }
    match p.verdict {
        Verdict::Asking => return Err(AskError::Pending),
        Verdict::Declined => {
            asks.pending = None;
            return Err(AskError::Declined);
        }
        Verdict::Approved { .. } => {}
    }
    let (what, generation) = (p.what, p.generation);
    asks.pending = None;
    asks.misses = 0;
    asks.not_before_ms = 0;
    drop(asks);
    // The one place a Consent is made: the person typed this ask's code,
    // and the approval has not lapsed.
    let approved = Consent::typed_back();
    let done = match what {
        Widening::Create => registry::create(approved),
        Widening::Grant { id, grants } => {
            registry::grant(id, generation, grants, approved).map(|_| 0)
        }
        Widening::Allow { id, port } => registry::allow(id, generation, port, approved).map(|_| 0),
        Widening::Cred { id, host } => {
            registry::grant_cred(id, generation, host, approved).map(|_| 0)
        }
    };
    done.map_err(AskError::Failed)
}

/// The asker takes its ask back. Allowed to its asker always, and counted
/// as a void like any other, so asking and withdrawing is no way to nag.
pub fn withdraw(asker: u32, ticket: u64) -> Result<(), AskError> {
    let mut asks = crate::smp::lock_responsive(&ASKS);
    match asks.pending.as_ref() {
        Some(p) if p.ticket == ticket && p.asker == asker => {
            void(&mut asks);
            Ok(())
        }
        _ => Err(AskError::Unknown),
    }
}

/// Whether the kernel keeps this key event (input_ring post_stamped):
/// `poster` is the posting process's thread group, 0 for the kernel's own.
/// With no code shown and no answer key held it answers without the lock.
pub fn takes(kind: u16, code: u32, poster: u32) -> bool {
    if kind != answer::KIND_KEY_DOWN && kind != answer::KIND_KEY_UP {
        return false;
    }
    if !ASKING.load(SeqCst) && HELD.load(SeqCst) == 0 {
        return false;
    }
    let mut asks = crate::smp::lock_responsive(&ASKS);
    expire(&mut asks);
    let asking = matches!(asks.pending.as_ref().map(|p| p.verdict), Some(Verdict::Asking));
    let trusted = poster != 0 && asks.keyboards.contains(&poster);
    let (route, held) = answer::route(trusted, kind, code, asking, HELD.load(SeqCst));
    HELD.store(held, SeqCst);
    match route {
        Route::Pass => false,
        Route::Drop => true,
        Route::Answer => {
            typed(&mut asks, code);
            true
        }
    }
}

/// One key press into the shown ask.
fn typed(asks: &mut Asks, code: u32) {
    let Some(p) = asks.pending.as_mut() else { return };
    let approved = match answer::edit(p.entry, code) {
        Step::Typing(e) => {
            if e != p.entry {
                p.entry = e;
                redraw(p);
            }
            return;
        }
        Step::Submit(e) => answer::agrees(e, p.code),
        Step::Cancel => false,
    };
    if approved {
        p.verdict =
            Verdict::Approved { until_ms: now_ms().saturating_add(answer::APPROVAL_STANDS_MS) };
    } else {
        p.verdict = Verdict::Declined;
        missed(asks);
    }
    settle(asks);
}

/// The answer is in: keys are no longer the kernel's, except the ones
/// still held, and the strip is blanked. The ask stays, with its verdict,
/// until the asker collects it or it lapses.
fn settle(asks: &mut Asks) {
    ASKING.store(false, SeqCst);
    blank(asks);
}

fn missed(asks: &mut Asks) {
    asks.misses = asks.misses.saturating_add(1);
    asks.not_before_ms = now_ms().saturating_add(answer::wait_ms(asks.misses));
}

/// The ask voided: gone, the strip blanked if it was shown, and the wait
/// started unless a decline already started it.
fn void(asks: &mut Asks) {
    let verdict = asks.pending.as_ref().map(|p| p.verdict);
    asks.pending = None;
    ASKING.store(false, SeqCst);
    match verdict {
        Some(Verdict::Asking) => {
            missed(asks);
            blank(asks);
        }
        Some(Verdict::Approved { .. }) => missed(asks),
        Some(Verdict::Declined) | None => {}
    }
}

/// An ask unanswered past its minute, or an approval not applied in time,
/// is void. A decline stays until the asker collects it, or the minute is
/// out.
fn expire(asks: &mut Asks) {
    let now = now_ms();
    let over = match asks.pending.as_ref() {
        Some(p) => match p.verdict {
            Verdict::Approved { until_ms } => answer::lapsed(now, until_ms),
            _ => answer::lapsed(now, p.until_ms),
        },
        None => false,
    };
    if over {
        void(asks);
    }
}

fn redraw(p: &Pending) {
    if let Some(fb) = framebuffer::drawable() {
        strip::draw(&fb, &describe(p), p.code, p.entry);
    }
}

fn blank(asks: &mut Asks) {
    if let Some(fb) = framebuffer::drawable() {
        strip::erase(&fb);
    }
    asks.restore = true;
}

/// The rows a present must leave alone, from this row down, while a code is
/// shown; and whether the compositor's next present should draw the
/// strip's rows again, now that none is.
pub(crate) fn band(fb: &framebuffer::KernelFramebuffer) -> (Option<u32>, bool) {
    let mut asks = crate::smp::lock_responsive(&ASKS);
    if ASKING.load(SeqCst) {
        return (Some(strip::top(fb)), false);
    }
    let restore = asks.restore;
    asks.restore = false;
    (None, restore)
}

/// The strip's first row on `fb`, shown or not.
pub(crate) fn strip_top(fb: &framebuffer::KernelFramebuffer) -> u32 {
    strip::top(fb)
}

/// After a present that wrote rows `from..to`: if a code came to be shown
/// while it ran, the strip is drawn again over whatever the present left.
pub fn after_present(from: u32, to: u32) {
    let asks = crate::smp::lock_responsive(&ASKS);
    let Some(p) = asks.pending.as_ref() else { return };
    if !matches!(p.verdict, Verdict::Asking) {
        return;
    }
    if let Some(fb) = framebuffer::drawable() {
        if to > strip::top(&fb) && from < fb.height {
            strip::draw(&fb, &describe(p), p.code, p.entry);
        }
    }
}

/// A GPU driver is taking the screen: called once the console has stopped
/// and the draws under way have ended, before the driver is granted
/// anything. The ask is void and the strip's rows are blanked, so the
/// driver finds no code in the memory it is given.
pub(crate) fn screen_taken(fb: &framebuffer::KernelFramebuffer) {
    let mut asks = crate::smp::lock_responsive(&ASKS);
    let shown = matches!(asks.pending.as_ref().map(|p| p.verdict), Some(Verdict::Asking));
    void(&mut asks);
    if shown {
        strip::erase(fb);
    }
}

/// The workbench's generation if the registry's own rule would take `what`
/// now, so the person is never asked for a change that would then be
/// refused; 0 for `Create`.
fn would_take(what: Widening) -> Option<u64> {
    let standing = |id: u64, ok: &dyn Fn(Record) -> bool| {
        registry::record(id).filter(|r| ok(*r)).map(|r| r.generation)
    };
    match what {
        Widening::Create => Some(0),
        Widening::Grant { id, grants } => {
            standing(id, &|r| record::grant(r, grants, GRANTABLE).is_ok())
        }
        Widening::Allow { id, port } => standing(id, &|r| record::allow(r, port).is_ok()),
        Widening::Cred { id, host } => standing(id, &|r| record::grant_cred(r, host).is_ok()),
    }
}

/// The kernel's wording of the change, from what it holds. The one part
/// the asker chose, a host's name, is shown quoted as a host, already held
/// to lowercase letters, digits, '-' and '.', and cut short if long.
fn describe(p: &Pending) -> Line {
    let mut l = Line::new();
    match p.what {
        Widening::Create => {
            l.text(b"Make a new workbench.");
        }
        Widening::Grant { id, grants } => {
            l.text(b"Workbench ").dec(id).text(b": grant capabilities ").hex(grants).text(b".");
        }
        Widening::Allow { id, port } => {
            l.text(b"Workbench ").dec(id).text(b": let its programs reach port ");
            l.dec(u64::from(port)).text(b".");
        }
        Widening::Cred { id, .. } => {
            let shown = p.host_len.min(HOST_SHOWN);
            l.text(b"Workbench ").dec(id).text(b": use your git credential for the host \"");
            l.text(&p.host[..shown]);
            if shown < p.host_len {
                l.text(b"...");
            }
            l.text(b"\".");
        }
    }
    l
}
