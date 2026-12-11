//! Emit digital COM/SEG and buzzer transitions or compare them to normalized CSV.
//! All times are half OSC1 cycles. No inference of LCD electrode voltages.
use std::io::{BufWriter, Write};
use std::path::Path;
use tamagotchi::{Machine, diagnostic, rom};

fn lines(path: &str, header: &str) -> Result<Vec<String>, String> {
    let data = std::fs::read_to_string(Path::new(path)).map_err(|e| format!("{path} {e}"))?;
    let mut rows = data
        .trim_start_matches('\u{feff}')
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    if rows.next() != Some(header) {
        return Err(format!("Expected header {header} in {path}"));
    }
    Ok(rows.map(str::to_owned).collect())
}
fn events(path: &str) -> Result<Vec<(u64, u8)>, String> {
    if path == "-" {
        return Ok(vec![]);
    }
    let mut events = vec![];
    for row in lines(path, "tick,pressed")? {
        let (t, m) = row.split_once(',').ok_or("Missing input field")?;
        let tick = t.parse::<u64>().map_err(|_| "Invalid tick number")?;
        let mask = m.parse::<u8>().map_err(|_| "Invalid pressed mask")?;
        if mask > 7 || events.last().is_some_and(|&(last, _)| last >= tick) {
            return Err("Expected mask 0..7 with strictly increasing ticks".into());
        }
        events.push((tick, mask));
    }
    Ok(events)
}

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if !(2..=4).contains(&args.len()) {
        return Err("Usage: pins ROM_OR_DASH TICKS [INPUT_CSV_OR_DASH] [EXPECTED_CSV]".into());
    }
    let bytes = if args[0] == "-" {
        rom::encode(&diagnostic::build())
    } else {
        std::fs::read(&args[0]).map_err(|e| e.to_string())?
    };
    let mut m = Machine::new(&bytes)?;
    let ticks = args[1].parse::<u64>().map_err(|_| "Invalid tick count")?;
    if ticks == 0 || ticks > u64::MAX / 2 {
        return Err("Invalid capture length".into());
    }
    let mut events = events(args.get(2).map_or("-", String::as_str))?
        .into_iter()
        .peekable();
    let header = "half_tick,com,segments,bz";
    let expected = args.get(3).map(|path| lines(path, header)).transpose()?;
    let mut out = BufWriter::new(std::io::stdout().lock());
    if expected.is_none() {
        writeln!(out, "{header}").map_err(|e| e.to_string())?;
    }
    let mut last = None;
    let mut count = 0;
    for tick in 0..ticks {
        if events.peek().is_some_and(|&(at, _)| at == tick) {
            m.buttons(events.next().unwrap().1);
        }
        let samples = m.tick();
        if m.ticks() != tick + 1 {
            return Err(m.error());
        }
        let com = m.common();
        let seg = m.segments(com);
        for (half, sample) in samples.iter().enumerate() {
            let bz = u8::from(*sample > 0);
            let signals = (com, seg, bz);
            if last == Some(signals) {
                continue;
            }
            last = Some(signals);
            let line = format!("{},{com},{seg:010X},{bz}", 2 * tick + half as u64);
            if let Some(rows) = &expected {
                if rows.get(count) != Some(&line) {
                    return Err(format!(
                        "Difference on row {}. Captured {:?}, emulated {line}",
                        count + 2,
                        rows.get(count)
                    ));
                }
            } else {
                writeln!(out, "{line}").map_err(|e| e.to_string())?;
            }
            count += 1;
        }
    }
    if events.peek().is_some() {
        return Err("Input event is beyond capture length".into());
    }
    if let Some(rows) = expected {
        if count != rows.len() {
            return Err(format!(
                "Capture has {} more transitions",
                rows.len() - count
            ));
        }
        eprintln!("Matched {count} signal rows over {ticks} oscillator ticks.");
    }
    out.flush().map_err(|e| e.to_string())?;
    Ok(())
}
