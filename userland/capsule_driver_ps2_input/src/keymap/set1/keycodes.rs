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
pub const KEYCODE_LCTRL: u32 = 0x1001;
pub const KEYCODE_RCTRL: u32 = 0x1002;
pub const KEYCODE_LSHIFT: u32 = 0x1003;
pub const KEYCODE_RSHIFT: u32 = 0x1004;
pub const KEYCODE_LALT: u32 = 0x1005;
pub const KEYCODE_RALT: u32 = 0x1006;
pub const KEYCODE_LMETA: u32 = 0x1007;
pub const KEYCODE_RMETA: u32 = 0x1008;
pub const KEYCODE_CAPS: u32 = 0x1009;
pub const KEYCODE_NUMLK: u32 = 0x100A;
pub const KEYCODE_SCROLL: u32 = 0x100B;
pub const KEYCODE_F1: u32 = 0x1101;
pub const KEYCODE_F2: u32 = 0x1102;
pub const KEYCODE_F3: u32 = 0x1103;
pub const KEYCODE_F4: u32 = 0x1104;
pub const KEYCODE_F5: u32 = 0x1105;
pub const KEYCODE_F6: u32 = 0x1106;
pub const KEYCODE_F7: u32 = 0x1107;
pub const KEYCODE_F8: u32 = 0x1108;
pub const KEYCODE_F9: u32 = 0x1109;
pub const KEYCODE_F10: u32 = 0x110A;
pub const KEYCODE_F11: u32 = 0x110B;
pub const KEYCODE_F12: u32 = 0x110C;
pub const KEYCODE_UP: u32 = 0x1201;
pub const KEYCODE_DOWN: u32 = 0x1202;
pub const KEYCODE_LEFT: u32 = 0x1203;
pub const KEYCODE_RIGHT: u32 = 0x1204;
pub const KEYCODE_HOME: u32 = 0x1205;
pub const KEYCODE_END: u32 = 0x1206;
pub const KEYCODE_PGUP: u32 = 0x1207;
pub const KEYCODE_PGDN: u32 = 0x1208;
pub const KEYCODE_INS: u32 = 0x1209;
pub const KEYCODE_DEL: u32 = 0x120A;
// Print Screen (E0 37, and SysRq 54 with Alt held) and Pause (the E1
// sequence, and Break, E0 46, with Ctrl held), at the end of the block.
pub const KEYCODE_PRINT: u32 = 0x120B;
pub const KEYCODE_PAUSE: u32 = 0x120C;
// The system keys: the laptop's Fn volume keys, the power button and the
// sleep key. The router hands them to the desktop shell whatever window has
// focus. 0x1305 to 0x1308 are the lid and brightness keys the kernel posts.
pub const KEYCODE_MUTE: u32 = 0x1301;
pub const KEYCODE_VOLUME_DOWN: u32 = 0x1302;
pub const KEYCODE_VOLUME_UP: u32 = 0x1303;
pub const KEYCODE_POWER: u32 = 0x1304;
pub const KEYCODE_SLEEP: u32 = 0x1309;
