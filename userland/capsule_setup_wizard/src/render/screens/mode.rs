use crate::render;
use crate::render::chrome;
use crate::render::widgets::rows::{self, Row};
use crate::server::step::{default_key, list_nav, Outcome, K_ENTER, K_ENTER_LF, K_ESC};
use crate::state::Context;

/// The last row; the first is amnesic, and the one between unavailable.
pub use crate::keep::INSTALL;

/*
 * The exit status of Setup in its low byte: 0 starts the desktop, and 3 hands the
 * whole screen to the installer with no desktop behind it. The apps turned
 * off ride in the byte above (nonos_policy_proto::apps::exit_status).
 */
const EXIT_DESKTOP: u8 = 0;
pub const EXIT_INSTALLER: u8 = 3;

const MODES: &[Row] = &[
    Row {
        name: b"Amnesic",
        value: b"Default",
        help: b"Runs in memory and keeps none of this session. The one thing it may write to a disk is that you withdraw a consent an earlier boot kept there. Setup runs again on the next boot. To install later, type open install in the Terminal.",
        about: b"",
        shut: false,
    },
    Row {
        name: b"USB live",
        value: b"Unavailable",
        help: b"Would keep encrypted state on this stick. N\xD8NOS keeps state only on an NVMe, SATA or virtio disk today, and has no passphrase-keyed volume.",
        about: b"",
        shut: true,
    },
    Row {
        name: b"Install to this computer",
        value: b"",
        help: b"Opens the installer after setup. It writes N\xD8NOS to a disk you name and takes these answers and your signed programs along, so setup does not run there. The disk you booted from keeps none.",
        about: b"",
        shut: false,
    },
];

/// The rows where kernel setup keeps nothing: the Install one is shut and
/// says how to open it.
const MODES_NOTHING: &[Row] = &[
    MODES[0],
    MODES[1],
    Row {
        name: MODES[2].name,
        value: b"Off",
        help: b"Kernel setup keeps nothing on a disk, so no installer starts. Restart and choose Install in the boot menu, or press K there and set What is kept to What you chose.",
        about: b"",
        shut: true,
    },
];

/// The rows where no keyboard has sent a key: the installer is worked with
/// keys alone, so Install is shut and says why in one line.
const MODES_NO_KEYS: &[Row] = &[
    MODES[0],
    MODES[1],
    Row {
        name: MODES[2].name,
        value: b"Needs a keyboard",
        help: b"The installer is worked with keys alone, and no keyboard here has sent a key.",
        about: b"",
        shut: true,
    },
];

/// Whether a keyboard has sent a key in this setup: the pointer alone
/// cannot work the installer.
pub fn keyboard_works(ctx: &Context) -> bool {
    ctx.keyless.quiet.key_seen
}

/// Whether this mode keeps state across boots: Install, on the disk the
/// installer writes, and only with a keyboard to work the installer; an
/// Install chosen at boot with none falls back to Amnesic, as the review
/// says. Its answers stay out of the store of this boot (`keep::answers_for`).
pub fn keeps(ctx: &Context) -> bool {
    ctx.mode_confirmed == INSTALL && keyboard_works(ctx)
}

pub fn exit_code(ctx: &Context) -> i32 {
    let what = if keeps(ctx) { EXIT_INSTALLER } else { EXIT_DESKTOP };
    nonos_policy_proto::apps::exit_status(what, ctx.apps_off)
}

pub fn draw(ctx: &Context) {
    let sub: &[u8] = if ctx.install_boot {
        b"You chose Install N\xD8NOS at boot. Amnesic installs nothing."
    } else {
        b"Where does this computer keep what you do?"
    };
    let modes = if ctx.keeps_nothing {
        MODES_NOTHING
    } else if !keyboard_works(ctx) {
        MODES_NO_KEYS
    } else {
        MODES
    };
    render::frame(ctx, b"Mode", sub, chrome::LIST);
    rows::choice(&mut render::canvas(ctx), modes, ctx.mode_sel as usize);
}

pub fn on_key(ctx: &mut Context, code: u32) -> Outcome {
    if let Some(o) = list_nav(&mut ctx.mode_sel, MODES.len() as u8, code) {
        return o;
    }
    if code == K_ENTER || code == K_ENTER_LF {
        let shut = ctx.keeps_nothing || !keyboard_works(ctx);
        let Some(chosen) = crate::keep::confirm_mode(ctx.mode_sel, shut) else {
            return Outcome::Stay;
        };
        ctx.mode_confirmed = chosen;
    } else if code == K_ESC {
        ctx.mode_sel = ctx.mode_confirmed;
    }
    default_key(code)
}
