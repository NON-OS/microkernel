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

//! One entry per broker vector, `0x81` through `0xC0`.

use x86_64::structures::idt::InterruptStackFrame;

use super::gate::broker_irq_entry;
use crate::hardware::broker::irq::dispatch;

broker_irq_entry!(irq_broker_81, 0x81);
broker_irq_entry!(irq_broker_82, 0x82);
broker_irq_entry!(irq_broker_83, 0x83);
broker_irq_entry!(irq_broker_84, 0x84);
broker_irq_entry!(irq_broker_85, 0x85);
broker_irq_entry!(irq_broker_86, 0x86);
broker_irq_entry!(irq_broker_87, 0x87);
broker_irq_entry!(irq_broker_88, 0x88);
broker_irq_entry!(irq_broker_89, 0x89);
broker_irq_entry!(irq_broker_8a, 0x8A);
broker_irq_entry!(irq_broker_8b, 0x8B);
broker_irq_entry!(irq_broker_8c, 0x8C);
broker_irq_entry!(irq_broker_8d, 0x8D);
broker_irq_entry!(irq_broker_8e, 0x8E);
broker_irq_entry!(irq_broker_8f, 0x8F);
broker_irq_entry!(irq_broker_90, 0x90);
broker_irq_entry!(irq_broker_91, 0x91);
broker_irq_entry!(irq_broker_92, 0x92);
broker_irq_entry!(irq_broker_93, 0x93);
broker_irq_entry!(irq_broker_94, 0x94);
broker_irq_entry!(irq_broker_95, 0x95);
broker_irq_entry!(irq_broker_96, 0x96);
broker_irq_entry!(irq_broker_97, 0x97);
broker_irq_entry!(irq_broker_98, 0x98);
broker_irq_entry!(irq_broker_99, 0x99);
broker_irq_entry!(irq_broker_9a, 0x9A);
broker_irq_entry!(irq_broker_9b, 0x9B);
broker_irq_entry!(irq_broker_9c, 0x9C);
broker_irq_entry!(irq_broker_9d, 0x9D);
broker_irq_entry!(irq_broker_9e, 0x9E);
broker_irq_entry!(irq_broker_9f, 0x9F);
broker_irq_entry!(irq_broker_a0, 0xA0);
broker_irq_entry!(irq_broker_a1, 0xA1);
broker_irq_entry!(irq_broker_a2, 0xA2);
broker_irq_entry!(irq_broker_a3, 0xA3);
broker_irq_entry!(irq_broker_a4, 0xA4);
broker_irq_entry!(irq_broker_a5, 0xA5);
broker_irq_entry!(irq_broker_a6, 0xA6);
broker_irq_entry!(irq_broker_a7, 0xA7);
broker_irq_entry!(irq_broker_a8, 0xA8);
broker_irq_entry!(irq_broker_a9, 0xA9);
broker_irq_entry!(irq_broker_aa, 0xAA);
broker_irq_entry!(irq_broker_ab, 0xAB);
broker_irq_entry!(irq_broker_ac, 0xAC);
broker_irq_entry!(irq_broker_ad, 0xAD);
broker_irq_entry!(irq_broker_ae, 0xAE);
broker_irq_entry!(irq_broker_af, 0xAF);
broker_irq_entry!(irq_broker_b0, 0xB0);
broker_irq_entry!(irq_broker_b1, 0xB1);
broker_irq_entry!(irq_broker_b2, 0xB2);
broker_irq_entry!(irq_broker_b3, 0xB3);
broker_irq_entry!(irq_broker_b4, 0xB4);
broker_irq_entry!(irq_broker_b5, 0xB5);
broker_irq_entry!(irq_broker_b6, 0xB6);
broker_irq_entry!(irq_broker_b7, 0xB7);
broker_irq_entry!(irq_broker_b8, 0xB8);
broker_irq_entry!(irq_broker_b9, 0xB9);
broker_irq_entry!(irq_broker_ba, 0xBA);
broker_irq_entry!(irq_broker_bb, 0xBB);
broker_irq_entry!(irq_broker_bc, 0xBC);
broker_irq_entry!(irq_broker_bd, 0xBD);
broker_irq_entry!(irq_broker_be, 0xBE);
broker_irq_entry!(irq_broker_bf, 0xBF);
broker_irq_entry!(irq_broker_c0, 0xC0);
