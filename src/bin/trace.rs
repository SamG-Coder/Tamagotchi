//! Generate an instruction trace from the native core for comparison to capture logs.
use tamagotchi::{Machine, diagnostic, rom};
fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let bytes = match args.next().as_deref() {
        None | Some("-") => rom::encode(&diagnostic::build()),
        Some(p) => std::fs::read(p).map_err(|e| e.to_string())?,
    };
    let mut m = Machine::new(&bytes)?;
    let count = args
        .next()
        .map_or(Ok(256usize), |s| s.parse())
        .map_err(|_| "Invalid step count")?;
    println!("tick,retired,pc,op,a,b,x,y,sp,flags,halt,irq_count,clock,keys,lcd_crc32");
    for _ in 0..count {
        let c = m.cpu();
        println!(
            "{},{},{:04X},{:03X},{:X},{:X},{:03X},{:03X},{:02X},{:X},{},{},{:02X},{:X},{:08X}",
            m.ticks(),
            m.retired(),
            c.pc,
            m.opcode(),
            c.a,
            c.b,
            c.x,
            c.y,
            c.sp,
            c.flags,
            c.halted as u8,
            m.interrupts(),
            m.peek(0xf21) << 4 | m.peek(0xf20),
            m.peek(0xf40),
            crc32fast::hash(&m.lcd())
        );
        m.step();
        if !m.error().is_empty() {
            return Err(m.error());
        }
    }
    Ok(())
}
