//! Original board test firmware. All drawing, key actions and sound are
//! instructions in the ROM. Nothing in the emulator knows the test protocol.
use crate::rom::WORDS;

const RET: u16 = 0xfdf;
const EI: u16 = 0xf48;
const HALT: u16 = 0xff8;
const PSET: u16 = 0xe40;
const CALL: u16 = 0x400;
const JP_Z: u16 = 0x600;
const LD_Y: u16 = 0x800;
const LD_X: u16 = 0xb00;
const LD_A: u16 = 0xe00;
const LD_MY: u16 = 0xe30;
const LD_A_MY: u16 = 0xec3;
const LD_MY_A: u16 = 0xecc;
const FAN_A: u16 = 0xd80;
const CP_A: u16 = 0xdc0;
const AND_A: u16 = 0xc80;

pub fn build() -> Vec<u16> {
    let mut rom = vec![0xffb; WORDS];
    let mut put = |at: usize, code: &[u16]| {
        assert!(rom[at..at + code.len()].iter().all(|&op| op == 0xffb));
        rom[at..at + code.len()].copy_from_slice(code);
    };
    // M0 pattern, M1 pitch, M2 icon, M3 animation phase.
    put(0x100, &[0x020]);
    put(0x102, &[0x060]);
    put(0x106, &[0x080]);
    put(
        0x120,
        &[
            LD_A,
            0xfe0,
            0xff0,
            0xf80,
            0xf81,
            0xf82,
            0xf83,
            LD_A | 14,
            0xe80,
            LD_A | 15,
            0xe90, // XP=E, YP=F
            LD_Y | 0x76,
            LD_MY | 3,
            LD_Y | 0x72,
            LD_MY | 8,
            LD_Y | 0x10,
            LD_MY | 2, // 8 Hz
            LD_Y | 0x14,
            LD_MY | 7, // K00..K02
            PSET | 2,
            CALL,
            LD_Y | 0x71,
            LD_MY,
            EI,
            HALT,
            0x038, // resume at HALT after an interrupt
        ],
    );
    put(
        0x160,
        &[
            LD_Y,
            LD_A_MY, // acknowledge clock
            LD_Y | 0x76,
            LD_MY | 1, // service watchdog
            0xf63,
            PSET | 2,
            CALL,
            EI,
            RET,
        ],
    );
    put(
        0x180,
        &[
            LD_Y | 4,
            LD_A_MY,
            LD_Y | 0x40,
            LD_A_MY,
            FAN_A | 4,
            JP_Z | 0xa0,
            FAN_A | 2,
            JP_Z | 0xb0,
            FAN_A | 1,
            JP_Z | 0xc0,
            EI,
            RET,
        ],
    );
    put(0x1a0, &[0xf60, 0xfa0, AND_A | 3, 0xf80, 0x0d0]); // A cycles patterns
    put(
        0x1b0,
        &[
            0xf61,
            0xfa1,
            AND_A | 7,
            0xcc8,
            LD_Y | 0x74,
            LD_MY_A,
            LD_Y | 0x75,
            LD_MY | 8,
            EI,
            RET,
        ],
    ); // B plays a 62.5 ms tone
    put(0x1c0, &[0xf62, 0xfa2, AND_A | 7, 0xf82, 0x0d0]); // C selects an annunciator
    put(0x1d0, &[PSET | 2, CALL, EI, RET]);

    put(
        0x200,
        &[
            0xfa0,
            CP_A | 1,
            JP_Z | 0x30,
            CP_A | 2,
            JP_Z | 0x34,
            CP_A | 3,
            JP_Z | 0x38,
            0xfa3,
            AND_A | 6,
            JP_Z | 0x20,
            CP_A | 2,
            JP_Z | 0x24,
            CP_A | 4,
            JP_Z | 0x28,
            0x02c,
        ],
    );
    for j in 0..7 {
        put(0x220 + j * 4, &[PSET | (3 + j as u16), CALL, 0x040]);
    }
    let mut icons = vec![0xfa2];
    for i in 0..8 {
        icons.extend([CP_A | i, JP_Z | (0x60 + i * 6)]);
    }
    put(0x240, &icons);
    for i in 0..8 {
        let bits = 1u16 << i;
        put(
            0x260 + 6 * i,
            &[
                LD_X | 0x10,
                0xe20 | (bits & 15),
                LD_X | 0xb9,
                0xe20 | (bits >> 4),
                RET,
            ],
        );
    }
    // Two LBPX streams cover the upper and lower halves of the matrix.
    // No icon or unused drive lines are touched by the pattern renderer.
    for frame in 0..7 {
        let picture = pattern(frame);
        let mut code = Vec::new();
        for half in 0..2 {
            for (seg, columns) in [
                (0, (0..8).collect::<Vec<_>>()),
                (9, (8..16).collect()),
                (20, (24..32).rev().collect()),
                (29, (16..24).rev().collect()),
            ] {
                code.push(LD_X | (half * 128 + 2 * seg) as u16);
                for x in columns {
                    code.push(0x900 | ((picture[x] >> (half * 8)) & 255));
                }
            }
        }
        code.push(RET);
        put((3 + frame) * 256, &code);
    }
    rom
}

fn pattern(frame: usize) -> [u16; 32] {
    if frame == 4 {
        return std::array::from_fn(|i| if i % 2 == 0 { 0xaaaa } else { 0x5555 });
    }
    if frame == 5 {
        return [0xffff; 32];
    }
    if frame == 6 {
        return [0; 32];
    }

    // A small antenna robot, stars and a shadow for checking single-pixel detail.
    let bot = [
        "......###......",
        "......#.#......",
        ".......#.......",
        "...#########...",
        "..#.........#..",
        "..#.##...##.#..",
        "###.##...##.###",
        "#.#.........#.#",
        "###..#...#..###",
        "..#...###...#..",
        "...#########...",
        "....##...##....",
        "...###...###...",
    ];
    let mut pixels = [0u16; 32];
    let lift = usize::from(frame == 1 || frame == 2);
    for (y, row) in bot.iter().enumerate() {
        for (x, v) in row.bytes().enumerate() {
            if frame == 3 && y == 5 && (4..=10).contains(&x) {
                continue;
            }
            if v == b'#' {
                pixels[x + 8] |= 1 << (y + 1 - lift);
            }
        }
    }
    for x in (12..=18).step_by(2) {
        pixels[x] |= 0x8000;
    }
    for (i, (x, y)) in [(4, 5), (27, 10), (26, 2), (5, 12)].into_iter().enumerate() {
        pixels[x] |= 1 << y;
        if (i + lift) % 2 == 0 {
            pixels[x] |= 5 << (y - 1);
            pixels[x - 1] |= 1 << y;
            pixels[x + 1] |= 1 << y;
        }
    }
    pixels
}
