//! Tamagotchi P1 board. The same tick function drives native and WebAssembly.
mod bus;
pub mod cpu;
pub mod diagnostic;
pub mod rom;
use bus::Bus;
use cpu::Cpu;
use serde::{Deserialize, Serialize};
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

pub const HZ: u32 = 32768;
const MAGIC: &[u8; 4] = b"P1S1";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct State {
    cpu: Cpu,
    bus: Bus,
    ticks: u64,
    retired: u64,
    interrupts: u64,
    watchdog_resets: u32,
    left: u8,
    vector: Option<u8>,
}

impl State {
    fn reset(&mut self) {
        self.cpu.reset();
        self.bus.reset();
        self.left = 0;
        self.vector = None;
    }
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
pub struct Machine {
    rom: Vec<u16>,
    checksum: u32,
    state: State,
    fault: String,
}

impl Machine {
    pub fn cpu(&self) -> &Cpu {
        &self.state.cpu
    }
    pub fn from_words(rom: Vec<u16>) -> Self {
        let checksum = crc32fast::hash(&rom::encode(&rom));
        let mut cpu = Cpu::default();
        cpu.reset();
        Self {
            rom,
            checksum,
            fault: String::new(),
            state: State {
                cpu,
                bus: Bus::default(),
                ticks: 0,
                retired: 0,
                interrupts: 0,
                watchdog_resets: 0,
                left: 0,
                vector: None,
            },
        }
    }

    /// Clock a single tick. The signed buzzer levels are sampled at 65,536 Hz.
    /// A low output is -1, a high output is 1 and a disabled output is 0.
    pub fn tick(&mut self) -> [i8; 2] {
        if !self.fault.is_empty() {
            return [0; 2];
        }
        let s = &mut self.state;
        if s.left == 0 {
            if let Some(v) = s.bus.interrupt().filter(|_| s.cpu.accepts_interrupt()) {
                s.vector = Some(v);
                s.left = if s.cpu.halted { 14 } else { 12 };
            } else if !s.cpu.halted {
                let pc = s.cpu.pc;
                let Some(&op) = self.rom.get(pc as usize) else {
                    self.fault = format!("Unmapped ROM address {pc:04X}");
                    return [0; 2];
                };
                s.left = cpu::cycles(op);
                if s.left == 0 {
                    self.fault = format!("Undefined opcode {op:03X} at {pc:04X}");
                    return [0; 2];
                }
            }
        }
        let sample = s.bus.tick();
        s.ticks = s.ticks.wrapping_add(1);
        if s.left != 0 && !s.bus.expired() {
            s.left -= 1;
            if s.left == 0 {
                if let Some(v) = s.vector.take() {
                    s.cpu.interrupt(&mut s.bus, v);
                    s.interrupts = s.interrupts.wrapping_add(1);
                } else {
                    s.cpu.execute(&mut s.bus, self.rom[s.cpu.pc as usize]);
                    s.retired = s.retired.wrapping_add(1);
                }
            }
        }
        // A firmware clock reset can itself add a watchdog pulse.
        if s.bus.expired() {
            s.watchdog_resets = s.watchdog_resets.wrapping_add(1);
            s.reset();
        }
        sample
    }
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
impl Machine {
    /// Assemble the original board diagnostic in memory at startup.
    pub fn diagnostic() -> Machine {
        Self::from_words(diagnostic::build())
    }

    #[cfg_attr(target_arch = "wasm32", wasm_bindgen(constructor))]
    pub fn new(bytes: &[u8]) -> Result<Machine, String> {
        Ok(Self::from_words(rom::decode(bytes)?))
    }
    pub fn reset(&mut self) {
        self.fault.clear();
        self.state.reset();
    }
    pub fn buttons(&mut self, mask: u8) {
        self.state.bus.buttons(mask);
    }
    pub fn peek(&self, addr: u16) -> u8 {
        self.state.bus.peek(addr)
    }
    pub fn pc(&self) -> u16 {
        self.state.cpu.pc
    }
    pub fn opcode(&self) -> u16 {
        self.rom.get(self.pc() as usize).copied().unwrap_or(0xffff)
    }
    pub fn halted(&self) -> bool {
        self.state.cpu.halted
    }
    pub fn ticks(&self) -> u64 {
        self.state.ticks
    }
    pub fn retired(&self) -> u64 {
        self.state.retired
    }
    pub fn interrupts(&self) -> u64 {
        self.state.interrupts
    }
    pub fn watchdog_resets(&self) -> u32 {
        self.state.watchdog_resets
    }
    pub fn error(&self) -> String {
        self.fault.clone()
    }
    pub fn checksum(&self) -> u32 {
        self.checksum
    }
    /// Last common line driven by the display scanner.
    pub fn common(&self) -> u8 {
        self.state.bus.com()
    }
    /// Physical 40-bit SEG output latched for the requested COM line.
    pub fn segments(&self, com: u8) -> u64 {
        self.state.bus.segments(com)
    }
    pub fn lcd(&self) -> Vec<u8> {
        self.state.bus.display()
    }
    pub fn registers(&self) -> Vec<u16> {
        let c = &self.state.cpu;
        vec![
            c.pc,
            self.opcode(),
            c.a.into(),
            c.b.into(),
            c.x,
            c.y,
            c.sp.into(),
            c.flags.into(),
        ]
    }
    pub fn buzzer_hz(&self) -> f64 {
        let bus = &self.state.bus;
        if bus.sounding() {
            HZ as f64 / bus.period() as f64
        } else {
            0.0
        }
    }
    pub fn set_battery_mv(&mut self, mv: u16) {
        self.state.bus.battery_mv = mv;
    }
    pub fn battery_mv(&self) -> u16 {
        self.state.bus.battery_mv
    }
    pub fn run(&mut self, n: u32) {
        for _ in 0..n {
            if !self.fault.is_empty() {
                break;
            }
            self.tick();
        }
    }
    pub fn run_audio(&mut self, n: u32) -> Vec<i8> {
        let mut out = Vec::new();
        for _ in 0..n {
            if !self.fault.is_empty() {
                break;
            }
            out.extend(self.tick());
        }
        out
    }

    /// Stop at one retired instruction or interrupt entry, including a HALT wake.
    pub fn step(&mut self) {
        let target = (self.retired(), self.interrupts(), self.watchdog_resets());
        while target == (self.retired(), self.interrupts(), self.watchdog_resets())
            && self.fault.is_empty()
        {
            self.tick();
        }
    }
    pub fn save(&self) -> Vec<u8> {
        let mut out = MAGIC.to_vec();
        out.extend(self.checksum.to_le_bytes());
        out.extend(postcard::to_allocvec(&self.state).expect("serialize fixed-size state"));
        out.extend(crc32fast::hash(&out).to_le_bytes());
        out
    }
    pub fn restore(&mut self, data: &[u8]) -> Result<(), String> {
        if !(12..=2048).contains(&data.len()) || &data[..4] != MAGIC {
            return Err("Unrecognized P1 save format.".into());
        }
        let end = data.len() - 4;
        if data[end..] != crc32fast::hash(&data[..end]).to_le_bytes() {
            return Err("Damaged save file.".into());
        }
        if data[4..8] != self.checksum.to_le_bytes() {
            return Err("This save belongs to a different ROM.".into());
        }
        let (s, tail) =
            postcard::take_from_bytes::<State>(&data[8..end]).map_err(|_| "Invalid state data.")?;
        let op = self.rom.get(s.cpu.pc as usize).copied().unwrap_or(0xffff);
        let timing_ok = match s.vector {
            Some(v) => matches!(v, 2 | 4 | 6 | 8 | 10 | 12) && (1..=14).contains(&s.left),
            None => s.left == 0 || (s.left <= cpu::cycles(op) && !s.cpu.halted),
        };
        if !tail.is_empty() || !s.cpu.valid() || !s.bus.valid() || !timing_ok {
            return Err("Invalid machine state.".into());
        }
        self.state = s;
        self.fault.clear();
        Ok(())
    }
}

#[cfg(test)]
mod differential;

#[cfg(test)]
mod hardware_tests;
