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

pub use super::string_field::{StringField, STRING_CAP};

#[derive(Clone, Copy)]
pub struct Store {
    pub brightness: u8,
    pub mouse_sensitivity: u8,
    /* The displays, as nonos_policy_proto::displays: the scales and the accessibility by display. */
    pub display_layout: u8,
    pub display_scale: [u8; 4],
    pub display_access: [u8; 4],
    pub sound_enabled: bool,
    pub anonymous_mode: bool,
    pub nym_enabled: bool,
    pub theme: u8,
    pub keyboard_layout: u8,
    pub auto_wipe: bool,
    pub timezone: i8,
    pub screen_timeout: u8,
    pub language: u8,
    pub developer_mode: bool,
    pub hardware_crypto: bool,
    pub zk_attestation: bool,
    pub system_keys_generated: bool,
    pub notifications_enabled: bool,
    pub high_contrast: bool,
    pub font_size: u8,
    pub auto_lock_timeout: u8,
    pub lock_on_lid: bool,
    pub lock_inhibit_holds: bool,
    pub wifi_autoconnect: bool,
    pub animations_enabled: bool,
    pub cursor_size: u8,
    pub wallpaper: u8,
    pub clock_format24: bool,
    pub prefer_ipv6: bool,
    pub metered_connection: bool,
    pub proxy_mode: u8,
    pub wifi_radio: bool,
    pub bluetooth_radio: bool,
    pub airplane_mode: bool,
    pub wifi_ask_to_join: bool,
    pub volume: u8,
    pub audio_balance: u8,
    pub alert_sounds: bool,
    pub startup_chime: bool,
    pub persistent: bool,
    /* The apps first-boot setup turned off, as nonos_policy_proto::apps. */
    pub apps_off: u8,
    pub network_route: u8,
    /* The network of each optional app, as nonos_policy_proto::apps::routes. */
    pub app_routes: u64,
    /* The wallpapers kept, as nonos_policy_proto::wallpapers_kept. */
    pub wallpapers_kept: u64,
    pub kernel_aslr: bool,
    pub kernel_stack_guard: bool,
    pub kernel_nx_bit: bool,
    pub kernel_smep: bool,
    pub kernel_smap: bool,
    pub kernel_debug: bool,
    pub kernel_serial: bool,
    pub kernel_watchdog: bool,
    pub kernel_preempt: bool,
    pub kernel_hugepages: bool,
    pub kernel_iommu: bool,
    pub kernel_seccomp: bool,
    pub hostname: StringField,
    pub domainname: StringField,
    pub username: StringField,
    pub qwen_tier: StringField,
}
