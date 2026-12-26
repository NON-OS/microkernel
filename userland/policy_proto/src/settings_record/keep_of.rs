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

//! What becomes of each field of the store at the end of a boot, decided
//! field by field. The match names every one, so a field added to `Field`
//! does not compile until somebody decides for it here.

use crate::field::Field;

/// Whether a value outlives the boot it was set in, where the machine keeps
/// state at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keep {
    /// Written to the settings record, and put back at the next boot.
    Kept,
    /// Gone at power off: every boot starts from the default.
    Session,
}

/// The decision for `field`, each group with its reason.
pub const fn keep_of(field: Field) -> Keep {
    match field {
        // Who the person and the machine are, as Settings shows them.
        Field::Username
        | Field::Hostname
        | Field::QwenTier
        // The clock: a wrong zone or hour form is wrong at every boot.
        | Field::Timezone
        | Field::ClockFormat24
        // How the screen looks. Contrast, text size and reduced motion are
        // how some people can read it at all, so they never start over.
        | Field::Theme
        | Field::HighContrast
        | Field::FontSize
        | Field::AnimationsEnabled
        | Field::Wallpaper
        | Field::WallpapersKept
        // The displays on the desk, and a scale the eyes were given. The
        // colours and magnifier some need to read any screen, the lock too.
        | Field::DisplayLayout
        | Field::DisplayScale1
        | Field::DisplayScale2
        | Field::DisplayScale3
        | Field::DisplayScale4
        | Field::DisplayAccess1
        | Field::DisplayAccess2
        | Field::DisplayAccess3
        | Field::DisplayAccess4
        // The keyboard and the pointer under the hand of the person.
        | Field::KeyboardLayout
        | Field::MouseSensitivity
        // What may make a sound or interrupt, and how loud.
        | Field::NotificationsEnabled
        | Field::SoundEnabled
        | Field::Volume
        | Field::AlertSounds
        // The network: a radio turned off, or a private route, that came
        // back as the default would put a person online unasked.
        | Field::WifiRadio
        | Field::BluetoothRadio
        | Field::NetworkRoute
        | Field::AppRoutes
        // The apps setup turned off stay off.
        | Field::AppsOff
        // When the screen locks.
        | Field::AutoLockTimeout
        | Field::LockOnLid
        | Field::LockInhibitHolds
        // The one kernel switch of Settings.
        | Field::KernelPreempt => Keep::Kept,

        // It decides whether anything is kept. The done marker of setup turns
        // it on, never the record it is there to allow.
        Field::Persistent
        // What this boot found of the record, asked by Settings alone.
        | Field::KeptRefused
        // Both radios off until a restart, which brings them back as set.
        | Field::AirplaneMode
        // The panel has its own level, moved by the brightness keys; no
        // program reads or sets the number held here.
        | Field::Brightness
        // Read by a program, but no screen sets it: the default is the only
        // value it ever has.
        | Field::ScreenTimeout
        | Field::StartupChime
        | Field::DomainName
        // No program acts on these and no screen shows them.
        | Field::AnonymousMode
        | Field::NymEnabled
        | Field::AutoWipe
        | Field::Language
        | Field::DeveloperMode
        | Field::HardwareCrypto
        | Field::ZkAttestation
        | Field::SystemKeysGenerated
        | Field::WifiAutoconnect
        | Field::CursorSize
        | Field::PreferIpv6
        | Field::MeteredConnection
        | Field::ProxyMode
        | Field::WifiAskToJoin
        | Field::AudioBalance
        // Protections of the kernel, fixed when it is built. A kept value
        // could only claim one is off, or on, when it is not.
        | Field::KernelAslr
        | Field::KernelStackGuard
        | Field::KernelNxBit
        | Field::KernelSmep
        | Field::KernelSmap
        | Field::KernelDebug
        | Field::KernelSerial
        | Field::KernelWatchdog
        | Field::KernelHugepages
        | Field::KernelIommu
        | Field::KernelSeccomp => Keep::Session,
    }
}
