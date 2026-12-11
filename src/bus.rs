//! E0C6S46 data space and peripherals, clocked by a single OSC1 timebase.
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub(crate) struct Bus {
    ram: [[u8; 32]; 20],
    lcd: [[u8; 16]; 10],
    factors: [u8; 6],
    masks: [u8; 6],
    keys: [u8; 2],
    relation: u8,
    r: [u8; 5],
    p: [u8; 4],
    ctl: [u8; 16], // F70..F7F, excluding self-clearing strobes
    divider: u16,  // OSC1 / 1024 frame divider
    active_com: u8,
    rows: [u64; 16], // Last set of 40 driven segments on each common
    clock: u8,
    watchdog: u8,
    sw_low: u8,
    sw_high: u8,
    sw_phase: u8,
    timer: u8,
    reload: u8,
    serial: u8,
    armed: bool,
    serial_bits: u8,
    serial_phase: u8,
    tone_phase: u8,
    envelope: u8,
    env_ticks: u8,
    shot_waiting: bool,
    shot: u8,
    pub(crate) battery_mv: u16,
}

const MASKS: [u8; 6] = [15, 3, 1, 1, 15, 15];

impl Default for Bus {
    fn default() -> Self {
        Self {
            ram: [[0; 32]; 20],
            lcd: [[0; 16]; 10],
            factors: [0; 6],
            masks: [0; 6],
            keys: [15; 2],
            relation: 15,
            r: [0, 0, 0, 0, 15],
            p: [0; 4],
            ctl: [0, 8, 8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            divider: 0,
            active_com: 0,
            rows: [0; 16],
            clock: 0,
            watchdog: 0,
            sw_low: 0,
            sw_high: 0,
            sw_phase: 0,
            timer: 0,
            reload: 0,
            serial: 0,
            armed: false,
            serial_bits: 0,
            serial_phase: 0,
            tone_phase: 0,
            envelope: 0,
            env_ticks: 0,
            shot_waiting: false,
            shot: 0,
            battery_mv: 3000,
        }
    }
}

impl Bus {
    pub(crate) fn reset(&mut self) {
        // Undefined storage is retained on a warm reset.
        *self = Self {
            ram: self.ram,
            lcd: self.lcd,
            keys: self.keys,
            battery_mv: self.battery_mv,
            reload: self.reload,
            timer: self.timer,
            ..Self::default()
        };
    }

    pub(crate) fn valid(&self) -> bool {
        self.ram
            .iter()
            .flatten()
            .chain(self.lcd.iter().flatten())
            .chain(&self.ctl)
            .chain(&self.keys)
            .chain(&self.r)
            .chain(&self.p)
            .chain(&self.masks)
            .chain(&self.factors)
            .all(|v| *v < 16)
            && self.relation < 16
            && self.sw_low < 10
            && self.sw_high < 10
            && self.sw_phase < 3
            && self.envelope < 8
            && self.env_ticks < 32
            && self.tone_phase < 56
            && self.shot <= 16
            && self.serial_bits <= 8
            && self.serial_phase < 4
            && self.watchdog < 4
            && self.divider < 1024
            && self.active_com < 16
            && self.rows.iter().all(|r| *r < 1 << 40)
    }

    pub(crate) fn peek(&self, addr: u16) -> u8 {
        let a = addr as usize;
        match addr {
            0..=0x27f => self.ram[a / 32][a % 32],
            0xe00..=0xe4f => self.lcd[(a - 0xe00) / 16][a % 16],
            0xe80..=0xecf => self.lcd[5 + (a - 0xe80) / 16][a % 16],
            0xf00..=0xf05 => self.factors[a % 16],
            0xf10..=0xf15 => self.masks[a % 16],
            0xf20 => self.clock & 15,
            0xf21 => self.clock >> 4,
            0xf22 => self.sw_low,
            0xf23 => self.sw_high,
            0xf24 => self.timer & 15,
            0xf25 => self.timer >> 4,
            0xf26 => self.reload & 15,
            0xf27 => self.reload >> 4,
            0xf30 => self.serial & 15,
            0xf31 => self.serial >> 4,
            0xf40 => self.keys[0],
            0xf41 => self.relation,
            0xf42 => self.keys[1],
            0xf50..=0xf54 => self.r[a % 16],
            0xf60..=0xf63 => {
                let n = a % 16;
                if self.ctl[13] & (1 << n) != 0 {
                    self.p[n]
                } else if self.ctl[14] & (1 << n) == 0 {
                    15
                } else {
                    0
                }
            }
            0xf73 => {
                let mode = self.ctl[3];
                let low = mode & 4 == 0
                    || self.battery_mv < [2200, 2500, 3100, 4200][(mode & 3) as usize];
                mode | (low as u8) << 3
            }
            0xf75 => self.ctl[5] | ((self.shot_waiting || self.shot != 0) as u8) << 3,
            0xf70..=0xf7e => self.ctl[a % 16],
            _ => 0,
        }
    }

    pub(crate) fn read(&mut self, addr: u16) -> u8 {
        let v = self.peek(addr);
        match addr {
            0xf00..=0xf05 => self.factors[addr as usize % 16] = 0,
            0xf30..=0xf31 => self.armed = true,
            _ => (),
        }
        v
    }

    pub(crate) fn write(&mut self, addr: u16, v: u8) {
        let a = addr as usize;
        let v = v & 15;
        match addr {
            0..=0x27f => self.ram[a / 32][a % 32] = v,
            0xe00..=0xe4f => self.lcd[(a - 0xe00) / 16][a % 16] = v,
            0xe80..=0xecf => self.lcd[5 + (a - 0xe80) / 16][a % 16] = v,
            0xf10..=0xf13 => self.masks[a % 16] = v & MASKS[a % 16],
            0xf14..=0xf15 => {
                let n = a - 0xf14;
                let prev = self.mismatch(n);
                self.masks[4 + n] = v;
                self.key_edge(n, prev);
            }
            0xf26 => self.reload = (self.reload & 240) | v,
            0xf27 => self.reload = (self.reload & 15) | v << 4,
            0xf30..=0xf31 => {
                self.serial = if addr == 0xf30 {
                    (self.serial & 240) | v
                } else {
                    (self.serial & 15) | v << 4
                };
                self.armed = true;
            }
            0xf41 => {
                let prev = self.mismatch(0);
                self.relation = v;
                self.key_edge(0, prev);
            }
            0xf50..=0xf54 => self.r[a % 16] = v,
            0xf60..=0xf63 => self.p[a % 16] = v,
            0xf70..=0xf72 | 0xf74 | 0xf79 | 0xf7b | 0xf7d..=0xf7e => self.ctl[a % 16] = v,
            0xf73 => self.ctl[3] = v & 7,
            0xf75 => {
                if v & 4 != 0 || v & 1 == 0 || self.ctl[5] & 1 == 0 {
                    self.envelope = 0;
                    self.env_ticks = 0;
                }
                if v & 8 != 0 && self.r[4] & 8 != 0 && self.shot == 0 {
                    self.shot_waiting = true;
                }
                self.ctl[5] = v & 3;
            }
            0xf76 => {
                if v & 2 != 0 {
                    self.set_clock(0);
                }
                if v & 1 != 0 {
                    self.watchdog = 0;
                }
            }
            0xf77 => {
                if v & 2 != 0 {
                    self.sw_low = 0;
                    self.sw_high = 0;
                    self.sw_phase = 0;
                }
                self.ctl[7] = v & 1;
            }
            0xf78 => {
                if v & 2 != 0 {
                    self.timer = self.reload;
                }
                self.ctl[8] = v & 1;
            }
            0xf7a => {
                self.ctl[10] = v & 7;
                if v & 8 != 0 && self.armed && self.serial_bits == 0 {
                    self.armed = false;
                    self.serial_bits = 8;
                    self.serial_phase = 0;
                }
            }
            _ => (),
        }
    }

    fn mismatch(&self, n: usize) -> bool {
        let expected = if n == 0 { self.relation } else { 15 };
        (self.keys[n] ^ expected) & self.masks[n + 4] != 0
    }

    fn key_edge(&mut self, n: usize, prev: bool) {
        if !prev && self.mismatch(n) {
            self.factors[n + 4] = 1;
        }
    }

    pub(crate) fn buttons(&mut self, pressed: u8) {
        // Bit 2 = left (A), bit 1 = middle (B), bit 0 = right (C).
        let prev = self.mismatch(0);
        self.keys[0] = 15 ^ (pressed & 7);
        self.key_edge(0, prev);
    }

    pub(crate) fn interrupt(&self) -> Option<u8> {
        // Priority is not the address order of the factor registers.
        for (n, vector) in [(2, 12), (3, 10), (5, 8), (4, 6), (1, 4), (0, 2)] {
            let enabled = if n >= 4 {
                self.factors[n] != 0 // K masks gate the latch, not its output
            } else {
                self.masks[n] & self.factors[n] != 0
            };
            if enabled {
                return Some(vector);
            }
        }
        None
    }

    fn set_clock(&mut self, value: u8) {
        let falling = self.clock & !value;
        for (bit, mask) in [(4, 1), (16, 2), (64, 4), (128, 8)] {
            if falling & bit != 0 {
                self.factors[0] |= mask;
            }
        }
        if falling & 128 != 0 {
            self.watchdog += 1;
        }
        self.clock = value;
    }

    fn stopwatch(&mut self) {
        // Fig. 8.2.2.1 distributes four short tenths among six long ones.
        let short = matches!(self.sw_high, 2 | 3 | 6 | 7);
        let ticks = if self.sw_low.is_multiple_of(2) || (self.sw_low == 1 && !short) {
            3
        } else {
            2
        };
        self.sw_phase += 1;
        if self.sw_phase >= ticks {
            self.sw_phase = 0;
            self.sw_low += 1;
            if self.sw_low == 10 {
                self.sw_low = 0;
                self.factors[1] |= 1;
                self.sw_high += 1;
                if self.sw_high == 10 {
                    self.sw_high = 0;
                    self.factors[1] |= 2;
                }
            }
        }
    }

    fn sound_256hz(&mut self) {
        if self.shot_waiting {
            self.shot = if self.ctl[4] & 8 != 0 { 16 } else { 8 };
            self.shot_waiting = false;
        } else if self.shot > 0 {
            self.shot -= 1;
        }
        if self.ctl[5] & 1 != 0 && self.envelope < 7 {
            self.env_ticks += 1;
            if self.env_ticks >= if self.ctl[5] & 2 == 0 { 16 } else { 32 } {
                self.env_ticks = 0;
                self.envelope += 1;
            }
        }
    }

    pub(crate) fn sounding(&self) -> bool {
        self.r[4] & 8 == 0 || self.shot != 0
    }

    pub(crate) fn period(&self) -> u8 {
        [8, 10, 12, 14, 16, 20, 24, 28][(self.ctl[4] & 7) as usize]
    }

    // Two samples per OSC1 tick preserve the half-cycle envelope steps.
    fn audio(&mut self) -> [i8; 2] {
        if !self.sounding() {
            self.tone_phase = 0;
            return [0; 2];
        }
        let p = self.period() * 2;
        // Use the per-pitch maximum from Table 10.4.1. For the /10
        // and /14 divisors this differs from the prose approximation of 50%.
        let base = if self.ctl[4] & 2 == 0 { 8 } else { 12 };
        let high = (base - self.envelope) << ((self.ctl[4] >> 2) & 1);
        let mut out = [0; 2];
        for sample in &mut out {
            *sample = if self.tone_phase < high { 1 } else { -1 };
            self.tone_phase = (self.tone_phase + 1) % p;
        }
        out
    }

    /// The P1 has no external serial peer or clock. In master mode SIN idles high.
    fn serial_tick(&mut self) {
        let mode = self.ctl[10] & 3;
        if self.serial_bits != 0 && mode != 0 {
            self.serial_phase += 1;
            if self.serial_phase >= 1 << (3 - mode) {
                self.serial_phase = 0;
                self.serial = (self.serial << 1) | 1;
                self.serial_bits -= 1;
                if self.serial_bits == 0 {
                    self.factors[3] = 1;
                }
            }
        }
    }

    pub(crate) fn tick(&mut self) -> [i8; 2] {
        let sound = self.audio();
        // The LCD common is selected at the start of each row interval.
        // All three subsystems share the same free-running divider.
        if self.divider & 63 == 0 {
            self.scan_row();
        }
        self.divider = (self.divider + 1) & 1023;
        if self.divider & 127 == 0 {
            self.set_clock(self.clock.wrapping_add(1));
            if self.ctl[7] != 0 {
                self.stopwatch();
            }
        } else if self.divider & 127 == 64 {
            // Rising edge in Fig. 10.5.1, half a period before the clock counter.
            self.sound_256hz();
        }
        let src = self.ctl[9] & 7;
        // Sources 0 and 1 use K03, held high on the P1.
        if self.ctl[8] != 0 && src >= 2 && self.divider & ((1 << (9 - src)) - 1) == 0 {
            self.timer = self.timer.wrapping_sub(1);
            if self.timer == 0 {
                self.timer = self.reload;
                self.factors[2] = 1;
            }
        }
        if self.serial_bits != 0 {
            self.serial_tick();
        }
        sound
    }

    pub(crate) fn expired(&self) -> bool {
        self.watchdog >= 4
    }

    fn scan_row(&mut self) {
        let short = self.ctl[1] & 2 != 0;
        if short && self.divider & 127 != 0 {
            return;
        }
        let com = self.divider >> if short { 7 } else { 6 };
        if short {
            self.rows[8..].fill(0);
        }
        let mut lines = 0;
        if self.ctl[1] & 4 != 0 {
            lines = (1_u64 << 40) - 1;
        } else if self.ctl[1] & 8 == 0 {
            let start = 0xe00 + (com / 4) % 2 + 128 * (com / 8);
            for seg in 0..40 {
                let bit = (self.peek(start + 2 * seg) >> (com % 4)) & 1;
                lines |= (bit as u64) << seg;
            }
        }
        self.active_com = com as u8;
        self.rows[com as usize] = lines;
    }

    fn pin(&self, seg: u16, com: u16) -> u8 {
        ((self.rows[com as usize] >> seg) & 1) as u8
    }

    pub(crate) fn com(&self) -> u8 {
        self.active_com
    }

    pub(crate) fn segments(&self, com: u8) -> u64 {
        self.rows[(com & 15) as usize]
    }

    pub(crate) fn display(&self) -> Vec<u8> {
        // Physical glass wiring. The second half runs right-to-left.
        let mut pixels = vec![0; 520];
        for y in 0..16 {
            for x in 0..32 {
                let seg = match x {
                    0..=7 => x,
                    8..=15 => x + 1,
                    16..=23 => 52 - x,
                    _ => 51 - x,
                };
                pixels[(32 * y + x) as usize] = self.pin(seg, y);
            }
        }
        for j in 0..4 {
            pixels[512 + j] = self.pin(8, j as u16);
            pixels[516 + j] = self.pin(28, 12 + j as u16);
        }
        pixels
    }
}
