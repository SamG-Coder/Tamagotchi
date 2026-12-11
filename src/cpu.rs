//! E0C6200 instruction set. CPU manual tables 3.1 and 3.2, plus the
//! E0C6S46's exclusion of SLP. Addresses in this module are word addresses.
use crate::bus::Bus;
use serde::{Deserialize, Serialize};

pub const C: u8 = 1;
pub const Z: u8 = 2;
pub const D: u8 = 4;
pub const I: u8 = 8;

#[derive(Default, Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Cpu {
    pub pc: u16,
    pub a: u8,
    pub b: u8,
    pub x: u16,
    pub y: u16,
    pub sp: u8,
    pub flags: u8,
    pub halted: bool,
    pub prefix: Option<u8>,
    pub defer: bool,
}

#[derive(Copy, Clone)]
enum Alu {
    Add,
    Adc,
    Sub,
    Sbc,
    And,
    Or,
    Xor,
    Cp,
    Fan,
}
use Alu::*;

/// Zero marks an encoding absent from the chip's instruction tables.
pub fn cycles(op: u16) -> u8 {
    match op {
        0x100..=0x1ff | 0xfde => 12,
        0x400..=0x5ff
        | 0xa00..=0xaef
        | 0xaf0
        | 0xaf5
        | 0xafa
        | 0xaff
        | 0xc00..=0xdff
        | 0xf00..=0xf1f
        | 0xf28..=0xf2f
        | 0xf38..=0xf7f
        | 0xfdf
        | 0xfff => 7,
        0x000..=0x0ff
        | 0x200..=0x3ff
        | 0x600..=0x9ff
        | 0xb00..=0xbff
        | 0xe00..=0xe9b
        | 0xea0..=0xeab
        | 0xeb0..=0xebb
        | 0xec0..=0xecf
        | 0xee0..=0xeff
        | 0xf80..=0xfcb
        | 0xfd0..=0xfdb
        | 0xfe0..=0xfe8
        | 0xff0..=0xff8
        | 0xffb => 5,
        _ => 0,
    }
}

fn next(pc: u16) -> u16 {
    (pc & 0x1000) | ((pc + 1) & 0xfff)
}

impl Cpu {
    pub(crate) fn reset(&mut self) {
        self.pc = 0x100;
        self.flags &= Z | C;
        self.halted = false;
        self.prefix = None;
        self.defer = false;
    }

    pub(crate) fn valid(&self) -> bool {
        self.pc < 8192
            && self.x < 4096
            && self.y < 4096
            && (self.a | self.b | self.flags) < 16
            && self.prefix.is_none_or(|v| v < 32)
    }

    fn flag(&mut self, bit: u8, set: bool) {
        self.flags = (self.flags & !bit) | if set { bit } else { 0 };
    }

    fn zero(&mut self, v: u8) -> u8 {
        self.flag(Z, v == 0);
        v
    }

    fn add(&mut self, a: u8, b: u8, carry: u8, decimal: bool) -> u8 {
        let sum = a + b + carry;
        let adjust = decimal && sum >= 10;
        self.flag(C, adjust || sum >= 16);
        self.zero((if adjust { sum + 6 } else { sum }) & 15)
    }

    fn sub(&mut self, a: u8, b: u8, carry: u8, decimal: bool) -> u8 {
        let borrow = a < b + carry;
        self.flag(C, borrow);
        let diff = a.wrapping_sub(b + carry + if decimal && borrow { 6 } else { 0 });
        self.zero(diff & 15)
    }

    fn alu(&mut self, bus: &mut Bus, kind: Alu, reg: u8, a: u8, b: u8) {
        let c = self.flags & C;
        let dec = self.flags & D != 0;
        let value = match kind {
            Add => self.add(a, b, 0, dec),
            Adc => self.add(a, b, c, dec),
            Sub => self.sub(a, b, 0, dec),
            Sbc => self.sub(a, b, c, dec),
            And => self.zero(a & b),
            Or => self.zero(a | b),
            Xor => self.zero(a ^ b),
            Cp => {
                self.sub(a, b, 0, false);
                return;
            }
            Fan => {
                self.zero(a & b);
                return;
            }
        };
        self.put(bus, reg, value);
    }

    // The six index nibbles have the order XP, XH, XL, YP, YH, YL.
    fn index(&self, n: u8) -> u8 {
        let xy = if n < 3 { self.x } else { self.y };
        ((xy >> (8 - 4 * (n % 3))) & 15) as u8
    }

    fn set_index(&mut self, n: u8, v: u8) {
        let xy = if n < 3 { &mut self.x } else { &mut self.y };
        let shift = 8 - 4 * (n % 3);
        *xy = (*xy & !(15 << shift)) | ((v as u16) << shift);
    }

    fn inc(xy: &mut u16) {
        *xy = (*xy & 0xf00) | ((*xy + 1) & 255);
    }

    fn get(&self, bus: &mut Bus, n: u8) -> u8 {
        match n {
            0 => self.a,
            1 => self.b,
            2 => bus.read(self.x),
            3 => bus.read(self.y),
            4..=9 => self.index(n - 4),
            10 => self.flags,
            _ => unreachable!(),
        }
    }

    fn put(&mut self, bus: &mut Bus, n: u8, v: u8) {
        debug_assert!(v <= 15);
        match n {
            0 => self.a = v,
            1 => self.b = v,
            2 => bus.write(self.x, v),
            3 => bus.write(self.y, v),
            4..=9 => self.set_index(n - 4, v),
            // POP F restores I directly. The one-instruction delay is for SET F.
            10 => self.flags = v,
            _ => unreachable!(),
        }
    }

    fn push(&mut self, bus: &mut Bus, v: u8) {
        self.sp = self.sp.wrapping_sub(1);
        bus.write(self.sp as u16, v);
    }

    fn pop(&mut self, bus: &mut Bus) -> u8 {
        let v = bus.read(self.sp as u16);
        self.sp = self.sp.wrapping_add(1);
        v
    }

    fn push_pc(&mut self, bus: &mut Bus) {
        for shift in [8, 4, 0] {
            self.push(bus, ((self.pc >> shift) & 15) as u8);
        }
    }

    fn ret(&mut self, bus: &mut Bus) {
        let lo = self.pop(bus) as u16;
        let hi = self.pop(bus) as u16;
        let page = self.pop(bus) as u16;
        self.pc = (self.pc & 0x1000) | page << 8 | hi << 4 | lo;
    }

    fn lbpx(&mut self, bus: &mut Bus, byte: u8) {
        for v in [byte & 15, byte >> 4] {
            bus.write(self.x, v);
            Self::inc(&mut self.x);
        }
    }

    pub(crate) fn accepts_interrupt(&self) -> bool {
        self.flags & I != 0 && self.prefix.is_none() && !self.defer
    }

    pub(crate) fn interrupt(&mut self, bus: &mut Bus, vector: u8) {
        self.push_pc(bus);
        self.flags &= !I;
        self.halted = false;
        self.pc = (self.pc & 0x1000) | 0x100 | vector as u16;
    }

    /// Retire an already validated instruction on its last oscillator tick.
    pub(crate) fn execute(&mut self, bus: &mut Bus, op: u16) {
        let bank = self.pc & 0x1000;
        let page = self
            .prefix
            .take()
            .map_or(self.pc & 0x1f00, |p| (p as u16) << 8);
        self.pc = next(self.pc);
        self.defer = false;
        let byte = op as u8;
        let i = byte & 15;
        let r = (i >> 2) & 3;
        let q = i & 3;
        let dst = (byte >> 4) & 3;
        let step = byte as u16;
        match op {
            0x000..=0x0ff | 0x200..=0x3ff | 0x600..=0x7ff => {
                let jump = match op >> 8 {
                    2 => self.flags & C != 0,
                    3 => self.flags & C == 0,
                    6 => self.flags & Z != 0,
                    7 => self.flags & Z == 0,
                    _ => true,
                };
                if jump {
                    self.pc = page | step;
                }
            }
            0x100..=0x1ff => {
                self.ret(bus);
                self.lbpx(bus, byte);
            }
            0x400..=0x5ff => {
                self.push_pc(bus);
                self.pc = bank | (if op < 0x500 { page & 0xf00 } else { 0 }) | step;
            }
            0x800..=0x8ff => self.y = (self.y & 0xf00) | step,
            0x900..=0x9ff => self.lbpx(bus, byte),
            0xa00..=0xa7f => {
                let n = [1, 2, 4, 5][dst as usize];
                let a = self.index(n);
                if byte & 0x40 != 0 {
                    self.sub(a, i, 0, false);
                } else {
                    let v = self.add(a, i, self.flags & C, false);
                    self.set_index(n, v);
                }
            }
            0xa80..=0xaef | 0xf00..=0xf1f => {
                let kind = if op < 0xf00 {
                    [Add, Adc, Sub, Sbc, And, Or, Xor][(byte / 16 - 8) as usize]
                } else if op < 0xf10 {
                    Cp
                } else {
                    Fan
                };
                let a = self.get(bus, r);
                let b = if r == q { a } else { self.get(bus, q) };
                self.alu(bus, kind, r, a, b);
            }
            0xaf0..=0xaff | 0xe8c..=0xe8f => {
                let a = self.get(bus, q);
                let c = self.flags & C;
                let v = if op < 0xe00 {
                    self.flag(C, a & 8 != 0);
                    (a << 1 | c) & 15
                } else {
                    self.flag(C, a & 1 != 0);
                    a >> 1 | c << 3
                };
                // Follow the chip instruction tables for Z (core prose differs).
                self.zero(v);
                self.put(bus, q, v);
            }
            0xb00..=0xbff => self.x = (self.x & 0xf00) | step,
            0xc00..=0xdff => {
                let kind = [Add, Adc, And, Or, Xor, Sbc, Fan, Cp][((op - 0xc00) >> 6) as usize];
                let a = self.get(bus, dst);
                self.alu(bus, kind, dst, a, i);
            }
            0xe00..=0xe3f => self.put(bus, dst, i),
            0xe40..=0xe5f => self.prefix = Some(byte & 31),
            0xe60..=0xe6f => {
                bus.write(self.x, i);
                Self::inc(&mut self.x);
            }
            0xe70..=0xe7f => {
                bus.write(self.y, i);
                Self::inc(&mut self.y);
            }
            0xe80..=0xe8b | 0xe90..=0xe9b => {
                let v = self.get(bus, q);
                self.set_index(3 * (dst & 1) + r, v);
            }
            0xea0..=0xeab | 0xeb0..=0xebb => self.put(bus, q, self.index(3 * (dst & 1) + r)),
            0xec0..=0xecf | 0xee0..=0xeff => {
                let v = self.get(bus, q);
                self.put(bus, r, v);
                if byte >= 0xf0 {
                    Self::inc(&mut self.y);
                } else if byte >= 0xe0 {
                    Self::inc(&mut self.x);
                }
            }
            0xf28..=0xf2f | 0xf38..=0xf3f => {
                let a = self.get(bus, r);
                let b = if r == q { a } else { self.get(bus, q) };
                self.alu(bus, if op < 0xf30 { Adc } else { Sbc }, r, a, b);
                Self::inc(if r == 2 { &mut self.x } else { &mut self.y });
            }
            0xf40..=0xf4f => {
                self.flags |= i;
                self.defer = i & I != 0;
            }
            0xf50..=0xf5f => self.flags &= i,
            0xf60..=0xf7f => {
                let a = bus.read(i as u16);
                let v = if op < 0xf70 {
                    self.add(a, 1, 0, false)
                } else {
                    self.sub(a, 1, 0, false)
                };
                bus.write(i as u16, v);
            }
            0xf80..=0xf8f => bus.write(i as u16, self.a),
            0xf90..=0xf9f => bus.write(i as u16, self.b),
            0xfa0..=0xfaf => self.a = bus.read(i as u16),
            0xfb0..=0xfbf => self.b = bus.read(i as u16),
            0xfc0..=0xfca => {
                let v = self.get(bus, i);
                self.push(bus, v);
            }
            0xfcb => self.sp = self.sp.wrapping_sub(1),
            0xfd0..=0xfda => {
                let v = self.pop(bus);
                self.put(bus, i, v);
            }
            0xfdb => self.sp = self.sp.wrapping_add(1),
            0xfde..=0xfdf => {
                self.ret(bus);
                if op == 0xfde {
                    self.pc = next(self.pc);
                }
            }
            0xfe0..=0xfe3 => self.sp = (self.sp & 15) | self.get(bus, q) << 4,
            0xfe4..=0xfe7 => self.put(bus, q, self.sp >> 4),
            0xfe8 => self.pc = page | (self.b as u16) << 4 | self.a as u16,
            0xff0..=0xff3 => self.sp = (self.sp & 240) | self.get(bus, q),
            0xff4..=0xff7 => self.put(bus, q, self.sp & 15),
            0xff8 => self.halted = true,
            0xffb | 0xfff => (),
            _ => unreachable!("invalid opcode {op:03X} passed to execute"),
        }
    }
}
