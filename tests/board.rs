use tamagotchi::{HZ, Machine, diagnostic, rom};

fn diag() -> Machine {
    Machine::diagnostic()
}

#[test]
fn boot_and_exercise_diagnostic_rom() {
    let mut m = diag();
    m.run(2048);
    assert!(m.halted());
    assert_eq!(m.peek(0xf40), 15);
    assert_eq!(m.lcd()[512], 1);
    assert!(m.lcd()[..512].iter().sum::<u8>() > 50);
    for expected in [256, 512, 0] {
        m.buttons(4);
        m.run(2048);
        m.buttons(0);
        assert_eq!(m.lcd()[..512].iter().filter(|x| **x != 0).count(), expected);
    }
    for i in 1..=8 {
        m.buttons(1);
        m.run(2048);
        m.buttons(0);
        assert_eq!(m.lcd()[512 + i % 8], 1);
        assert_eq!(m.lcd()[512..].iter().sum::<u8>(), 1);
    }
    m.buttons(2);
    let audio = m.run_audio(1024);
    m.buttons(0);
    assert!(audio.contains(&1) && audio.contains(&-1));
    m.run(10 * HZ);
    assert_eq!(m.watchdog_resets(), 0);
    assert!(m.interrupts() >= 92);
    assert_eq!(m.error(), "");
}

#[test]
fn rom_format_roundtrips_and_rejects_bad_inputs() {
    let w = diagnostic::build();
    assert_eq!(crc32fast::hash(&rom::encode(&w)), 0x0d0b_dc93);
    for raw in [
        rom::encode(&w),
        w.iter().flat_map(|i| i.to_le_bytes()).collect(),
        w.iter().flat_map(|i| i.to_be_bytes()).collect(),
    ] {
        assert_eq!(rom::decode(&raw).unwrap(), w);
    }
    for bytes in [vec![0; 123], vec![255; 12288], vec![0; 9216]] {
        assert!(Machine::new(&bytes).is_err());
    }
}

#[test]
fn snapshots_are_exact_including_partial_instructions_and_irq_entry() {
    let mut a = diag();
    for dt in [1, 4, 8, 600, 1000, 2487, 7, 127, 997, 65537] {
        a.run(dt);
        let mut b = diag();
        b.restore(&a.save()).unwrap();
        a.buttons(2);
        b.buttons(2);
        let audio_a = a.run_audio(1659);
        let audio_b: Vec<_> = [1, 3, 1400, 255]
            .into_iter()
            .flat_map(|n| b.run_audio(n))
            .collect();
        assert_eq!(audio_a, audio_b);
        a.buttons(0);
        b.buttons(0);
        assert_eq!(a.save(), b.save());
    }
    let mut m = diag();
    m.run(4100);
    let mut n = diag();
    n.restore(&m.save()).unwrap();
    m.run(750);
    n.run(750);
    assert_eq!(m.save(), n.save());
}

#[test]
fn reject_incompatible_or_corrupt_state_atomically() {
    let mut a = diag();
    a.run(800);
    let original = a.save();
    let mut corrupt = original.clone();
    corrupt[18] ^= 0xf;
    assert!(a.restore(&corrupt).is_err());
    assert_eq!(a.save(), original);
    let mut words = diagnostic::build();
    words[0] = 0xabc;
    let mut b = Machine::from_words(words);
    assert!(b.restore(&original).is_err());
    assert!(b.restore(&[]).is_err());
}

#[test]
fn uninterrupted_minute_of_clock_interrupts() {
    let mut m = diag();
    m.run(60 * HZ + 2048);
    assert_eq!(m.interrupts(), 480);
    assert_eq!(m.watchdog_resets(), 0);
    assert_eq!(m.cpu().sp, 0);
    assert!(m.halted());
    assert!(m.error().is_empty());
}
