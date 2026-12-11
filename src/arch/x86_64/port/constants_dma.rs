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

//! ISA DMA controller port numbers: address, count and control registers
//! of both 8237 controllers, and the channel page registers.

pub const DMA1_ADDR_CH0: u16 = 0x00;
pub const DMA1_COUNT_CH0: u16 = 0x01;
pub const DMA1_ADDR_CH1: u16 = 0x02;
pub const DMA1_COUNT_CH1: u16 = 0x03;
pub const DMA1_ADDR_CH2: u16 = 0x04;
pub const DMA1_COUNT_CH2: u16 = 0x05;
pub const DMA1_ADDR_CH3: u16 = 0x06;
pub const DMA1_COUNT_CH3: u16 = 0x07;
pub const DMA1_STATUS_CMD: u16 = 0x08;
pub const DMA1_REQUEST: u16 = 0x09;
pub const DMA1_SINGLE_MASK: u16 = 0x0A;
pub const DMA1_MODE: u16 = 0x0B;
pub const DMA1_CLEAR_FLIP_FLOP: u16 = 0x0C;
pub const DMA1_MASTER_CLEAR: u16 = 0x0D;
pub const DMA1_CLEAR_MASK: u16 = 0x0E;
pub const DMA1_WRITE_MASK: u16 = 0x0F;

pub const DMA_PAGE_CH0: u16 = 0x87;
pub const DMA_PAGE_CH1: u16 = 0x83;
pub const DMA_PAGE_CH2: u16 = 0x81;
pub const DMA_PAGE_CH3: u16 = 0x82;
pub const DMA_PAGE_CH5: u16 = 0x8B;
pub const DMA_PAGE_CH6: u16 = 0x89;
pub const DMA_PAGE_CH7: u16 = 0x8A;

pub const DMA2_ADDR_CH4: u16 = 0xC0;
pub const DMA2_COUNT_CH4: u16 = 0xC2;
pub const DMA2_ADDR_CH5: u16 = 0xC4;
pub const DMA2_COUNT_CH5: u16 = 0xC6;
pub const DMA2_ADDR_CH6: u16 = 0xC8;
pub const DMA2_COUNT_CH6: u16 = 0xCA;
pub const DMA2_ADDR_CH7: u16 = 0xCC;
pub const DMA2_COUNT_CH7: u16 = 0xCE;
pub const DMA2_STATUS_CMD: u16 = 0xD0;
pub const DMA2_REQUEST: u16 = 0xD2;
pub const DMA2_SINGLE_MASK: u16 = 0xD4;
pub const DMA2_MODE: u16 = 0xD6;
pub const DMA2_CLEAR_FLIP_FLOP: u16 = 0xD8;
pub const DMA2_MASTER_CLEAR: u16 = 0xDA;
pub const DMA2_CLEAR_MASK: u16 = 0xDC;
pub const DMA2_WRITE_MASK: u16 = 0xDE;
