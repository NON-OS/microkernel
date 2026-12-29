pub struct Context {
    pub base: u64,
    /// The off-screen frame each screen is drawn in (render/show.rs), 0
    /// when none could be mapped and screens draw on `base` itself.
    pub back: u64,
    /// The shaded picture every screen stands on (render/art.rs), 0 for the
    /// plain ground.
    pub art: u64,
    /// It has not been asked for yet: the store of this boot may be loading.
    pub art_due: bool,
    /// The wallpapers the Appearance step has read to show.
    pub previews: crate::render::previews::Previews,
    /// Whether the compositor heard of every row shown (render/show.rs).
    pub commits: nonos_brand::screen::commits::Commits,
    pub width: u32,
    pub height: u32,
    pub stride: u32,
    pub compositor_port: u32,
    pub router_port: u32,
    pub policy_port: u32,
    pub step: u8,
    /// Where the screen shown can be pressed.
    pub spots: nonos_brand::screen::spots::Spots,
    /// Review edit and lock-screen history for this setup run.
    pub navigation: crate::server::step::Navigation,
    /// Row on the keyboard screen: an index into the layouts the drivers have.
    pub kbd_sel: u8,
    /// Hours from UTC.
    pub tz_off: i8,
    /// Row on the mode screen: amnesic, USB live, or install.
    pub mode_sel: u8,
    /// Mode accepted with Enter, initially the boot menu choice.
    pub mode_confirmed: u8,
    /* The boot menu asked to install, so the mode screen starts on Install. */
    pub install_boot: bool,
    /* Kernel setup keeps nothing on a disk, so Install is refused. */
    pub keeps_nothing: bool,
    /* The account name typed on the name step. */
    pub name: crate::name::NameState,
    pub host: crate::host::HostState,
    /* The highlighted row of the Appearance step. */
    pub wall_sel: u8,
    /* The wallpaper of the desktop, by catalog index; always one of those kept. */
    pub wall_desktop: u8,
    /* The wallpapers kept, as nonos_policy_proto::wallpapers_kept. */
    pub walls_kept: u64,
    /// 1 when installed programs may run. Starts at what an earlier boot
    /// decided, so setup shows the standing choice rather than asking again.
    pub local_sel: u8,
    pub local_was: bool,
    /// The disk was still loading when setup asked, so it asks again.
    pub local_pending: bool,
    /// The store had not loaded when setup began (keep::Kept::Late): screen
    /// 1 says so, and the store is asked again until it has.
    pub store_late: bool,
    /// Kept answers a late store brought while screen 1 was shown: the
    /// runner starts the desktop on them (server/late.rs).
    pub late_kept: Option<u8>,
    /// Set when this boot kept its answers and shows only the step that asks
    /// for consent again; holds the kept apps choice the desktop starts with.
    pub asking_again: Option<u8>,
    /// The step that asks again was asked for in Settings (`consent::mark`),
    /// not by a consent that no longer holds.
    pub asked_in_settings: bool,
    /// The consent given again, being kept on this disk (server/ask.rs).
    pub keeping: Option<crate::keep::sure::Sure>,
    pub net: crate::network::NetState,
    /* Row on the route screen: the default network, the mixnet first. */
    pub route_sel: u8,
    /* This machine memory and the Qwen tier chosen by fit to it. */
    pub qwen: crate::qwen::QwenState,
    /* The app switches this image carries, those turned off, and the row. */
    pub apps_present: u8,
    pub apps_off: u8,
    pub apps_sel: u8,
    /* The answers the settings service refused when setup applied them, as
     * render::screens::unsaved bits, and whether the review has said so. */
    pub unsaved: u16,
    pub unsaved_told: bool,
    /* The passphrase of the lock screen, until the review sends it. */
    pub lock: crate::lock::LockStep,
    /* No key has come: what was found, and the keyboard on screen (keyless/). */
    pub keyless: crate::keyless::Keyless,
}

impl Context {
    pub fn new(
        base: u64,
        width: u32,
        height: u32,
        stride: u32,
        compositor_port: u32,
        router_port: u32,
        policy_port: u32,
    ) -> Self {
        let install_boot = crate::setup::machine::install_boot();
        let mode = if install_boot { crate::render::screens::mode::INSTALL } else { 0 };
        Self {
            base,
            back: 0,
            art: 0,
            art_due: true,
            previews: Default::default(),
            commits: Default::default(),
            width,
            height,
            stride,
            compositor_port,
            router_port,
            policy_port,
            step: 0,
            spots: Default::default(),
            navigation: crate::server::step::Navigation::default(),
            kbd_sel: 0,
            tz_off: 0,
            mode_sel: mode,
            mode_confirmed: mode,
            install_boot,
            keeps_nothing: crate::setup::machine::keeps_nothing_boot(),
            name: crate::name::NameState::new(),
            host: crate::host::HostState::new(),
            wall_sel: crate::render::screens::appearance::DESKTOP_DEFAULT,
            wall_desktop: crate::render::screens::appearance::DESKTOP_DEFAULT,
            walls_kept: nonos_policy_proto::wallpapers_kept::ALL,
            local_sel: 0,
            local_was: false,
            local_pending: false,
            store_late: false,
            late_kept: None,
            asking_again: None,
            asked_in_settings: false,
            keeping: None,
            net: crate::network::NetState::new(),
            route_sel: 0,
            qwen: crate::qwen::QwenState::read(),
            apps_present: crate::apps::present(),
            apps_off: 0,
            apps_sel: 0,
            unsaved: 0,
            unsaved_told: false,
            lock: crate::lock::LockStep::new(),
            keyless: Default::default(),
        }
    }
}
