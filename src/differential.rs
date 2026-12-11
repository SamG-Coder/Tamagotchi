//! Compare register, RAM and cycle outputs with 64 seeded MAME cases per encoding.
//! tools/reference.py builds the independent fingerprints without any game data.
use crate::{
    bus::Bus,
    cpu::{Cpu, cycles},
};

#[test]
fn opcode_fingerprints() {
    let reference = include_str!("../tests/opcode-hashes.txt");
    assert_eq!(reference.lines().count(), 4096);
    let mut differences = Vec::new();
    for (op, line) in (0..4096u16).zip(reference.lines()) {
        let expected = u32::from_str_radix(line, 16).unwrap();
        let actual = if cycles(op) == 0 { 0 } else { fingerprint(op) };
        if actual != expected {
            differences.push(op);
        }
    }
    // MAME swaps LD SPH,r and LD SPL,r. Keep the eight disagreements
    // visible, with a separate Epson-based test for the intended semantics.
    assert_eq!(
        differences,
        [0xfe0, 0xfe1, 0xfe2, 0xfe3, 0xff0, 0xff1, 0xff2, 0xff3]
    );
}

#[test]
fn stack_nibbles_follow_epson_core_page_56() {
    for r in 0..4 {
        let mut cpu = Cpu {
            a: 3,
            b: 7,
            x: 0x10,
            y: 0x11,
            sp: 0x9b,
            ..Cpu::default()
        };
        let mut bus = Bus::default();
        bus.write(0x10, 15);
        bus.write(0x11, 12);
        let v = [3, 7, 15, 12][r as usize];
        cpu.execute(&mut bus, 0xfe0 + r);
        assert_eq!(cpu.sp, v << 4 | 11);
        cpu.sp = 0x9b;
        cpu.execute(&mut bus, 0xff0 + r);
        assert_eq!(cpu.sp, 0x90 | v);
    }
}
fn fingerprint(op: u16) -> u32 {
    let mut h = 2166136261u32;
    let mut mix = |v: u16| h = (h ^ v as u32).wrapping_mul(16777619);
    for seed in 0..64u32 {
        let mut s = (op as u32 + 1) * 7919 + seed;
        let mut rnd = || {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223);
            (s >> 16) as u16
        };
        let mut cpu = Cpu {
            flags: (seed & 15) as u8,
            a: (rnd() & 15) as u8,
            b: (rnd() & 15) as u8,
            sp: if seed % 4 == 0 { 0 } else { rnd() as u8 },
            x: ((rnd() & 1) << 8) | ((rnd() & 15) << 4) | (rnd() & 15),
            y: ((rnd() & 1) << 8) | ((rnd() & 15) << 4) | (rnd() & 15),
            pc: if seed % 3 == 0 { 0xfff } else { rnd() % 6144 },
            prefix: if seed % 2 == 0 {
                Some(((rnd() >> 8) & 31) as u8)
            } else {
                None
            },
            ..Cpu::default()
        };
        let mut bus = Bus::default();
        for i in 0..640 {
            bus.write(i, rnd() as u8 & 15);
        }
        cpu.execute(&mut bus, op);
        for value in [
            cycles(op) as u16,
            cpu.pc,
            (cpu.prefix.unwrap_or(0) as u16) << 8,
            cpu.halted as u16,
            cpu.flags as u16,
            cpu.a as u16,
            cpu.b as u16,
            cpu.sp as u16,
            cpu.x,
            cpu.y,
        ] {
            mix(value);
        }
        for i in 0..640 {
            mix(bus.peek(i) as u16);
        }
    }
    h
}
