use super::*;

fn program(ops: &[u16]) -> Machine {
    let mut words = vec![0xffb; rom::WORDS];
    words[0x100..0x100 + ops.len()].copy_from_slice(ops);
    Machine::from_words(words)
}

fn run_bus(bus: &mut Bus, ticks: usize) {
    for _ in 0..ticks {
        bus.tick();
    }
}

#[test]
fn documented_cycle_boundaries_and_page_wrap() {
    let mut m = program(&[0xe09, 0xf44, 0xc01, 0xe51, 0x042]);
    m.run(4);
    assert_eq!(m.cpu().a, 0);
    m.run(1);
    assert_eq!(m.cpu().a, 9);
    m.run(14);
    assert_eq!(m.cpu().flags, 7);
    assert_eq!(m.cpu().a, 0);
    m.run(10);
    assert_eq!(m.pc(), 0x1142);
    m.state.cpu.pc = 0x1ff;
    m.step();
    assert_eq!(m.pc(), 0x200);
    m.state.cpu.pc = 0xfff;
    m.step();
    assert_eq!(m.pc(), 0);
}

#[test]
fn bcd_and_binary_carry() {
    let mut b = Bus::default();
    for radix in [10u8, 16] {
        for a in 0..radix {
            for n in 0..radix {
                for carry in 0..2 {
                    let mut c = Cpu {
                        a,
                        flags: carry | if radix == 10 { 4 } else { 0 },
                        ..Cpu::default()
                    };
                    c.execute(&mut b, 0xc40 + n as u16);
                    assert_eq!(c.a, (a + n + carry) % radix);
                    assert_eq!(c.flags & 1, u8::from(a + n + carry >= radix));
                    c.a = a;
                    c.flags = (c.flags & 4) | carry;
                    c.execute(&mut b, 0xd40 + n as u16);
                    assert_eq!(c.a, (radix + a - n - carry) % radix);
                    assert_eq!(c.flags & 1, u8::from(a < n + carry));
                }
            }
        }
    }
}

#[test]
fn call_and_retd_stack_and_index_wrap() {
    let mut m = program(&[0xbff, 0xe52, 0x410]);
    m.rom[0x210] = 0x1a3;
    m.run(17);
    assert_eq!((m.pc(), m.cpu().sp), (0x210, 253));
    assert_eq!([m.peek(253), m.peek(254), m.peek(255)], [3, 0, 1]);
    m.run(12);
    assert_eq!((m.pc(), m.cpu().x, m.cpu().sp), (0x103, 1, 0));
    assert_eq!([m.peek(0xff), m.peek(0)], [3, 10]);
}

#[test]
fn ei_and_pset_defer_pending_irq_through_bank_jump() {
    let mut m = program(&[0xf48, 0xe52, 0x0aa]);
    m.state.bus.write(0xf14, 4);
    m.buttons(4);
    m.run(17);
    assert_eq!(m.pc(), 0x12aa);
    m.run(11);
    assert_eq!(m.interrupts(), 0);
    m.run(1);
    assert_eq!(m.pc(), 0x1106);
    assert_eq!(m.cpu().flags & cpu::I, 0);
    assert_eq!(m.peek(255), 2);
    assert_eq!(m.peek(254), 10);
}

#[test]
fn clock_factors_latch_even_masked_and_clear_on_read() {
    let mut b = Bus::default();
    run_bus(&mut b, 1023);
    assert_eq!(b.peek(0xf00), 0);
    run_bus(&mut b, 1);
    assert_eq!(b.peek(0xf00), 1);
    run_bus(&mut b, 32768 - 1024);
    assert_eq!(b.peek(0xf00), 15);
    assert_eq!(b.interrupt(), None);
    b.write(0xf10, 8);
    assert_eq!(b.interrupt(), Some(2));
    assert_eq!(b.read(0xf00), 15);
    assert_eq!(b.read(0xf00), 0);
    assert_eq!(b.peek(0xf20) | b.peek(0xf21), 0);
}

#[test]
fn stopwatch_exact_divider_sequence() {
    let mut b = Bus::default();
    b.write(0xf77, 3);
    for (i, ticks) in [26, 26, 25, 25, 26, 26, 25, 25, 26, 26]
        .into_iter()
        .enumerate()
    {
        run_bus(&mut b, ticks * 128 - 1);
        assert_eq!(b.peek(0xf22), 9);
        assert_eq!(b.peek(0xf23), i as u8);
        run_bus(&mut b, 1);
        assert_eq!(b.peek(0xf22), 0);
    }
    assert_eq!(b.read(0xf01), 3);
    assert_eq!(b.peek(0xf23), 0);
}

#[test]
fn timer_divisors_reload_and_priority() {
    for select in 2..=7 {
        let mut b = Bus::default();
        b.write(0xf12, 1);
        b.write(0xf14, 1);
        b.buttons(1);
        b.write(0xf79, select);
        b.write(0xf26, 3);
        b.write(0xf78, 3);
        run_bus(&mut b, 3 * (1 << (9 - select)) - 1);
        assert_eq!(b.interrupt(), Some(6));
        assert_eq!(b.peek(0xf24), 1);
        run_bus(&mut b, 1);
        assert_eq!(b.interrupt(), Some(12));
        assert_eq!(b.read(0xf02), 1);
        assert_eq!(b.peek(0xf24), 3);
        assert_eq!(b.interrupt(), Some(6));
    }
    let mut b = Bus::default();
    b.write(0xf79, 7);
    b.write(0xf78, 3);
    run_bus(&mut b, 1023);
    assert_eq!(b.read(0xf02), 0);
    run_bus(&mut b, 1);
    assert_eq!(b.read(0xf02), 1);
}

#[test]
fn serial_requires_data_access_and_master_clock() {
    for mode in 1..=3 {
        let mut b = Bus::default();
        b.write(0xf7a, 8 | mode);
        run_bus(&mut b, 64);
        assert_eq!(b.read(0xf03), 0);
        b.write(0xf31, 0);
        b.write(0xf7a, 8 | mode);
        run_bus(&mut b, 8 * (1 << (3 - mode)) - 1);
        assert_eq!(b.read(0xf03), 0);
        run_bus(&mut b, 1);
        assert_eq!(b.read(0xf03), 1);
        assert_eq!(b.read(0xf31), 15);
    }
}

#[test]
fn relation_matches_group_before_another_input_edge() {
    let mut b = Bus::default();
    b.buttons(4);
    assert_eq!(b.read(0xf04), 0);
    b.write(0xf14, 7);
    assert_eq!(b.read(0xf04), 1);
    b.buttons(6);
    assert_eq!(b.read(0xf04), 0);
    b.buttons(0);
    b.buttons(1);
    assert_eq!(b.peek(0xf40), 14);
    assert_eq!(b.read(0xf04), 1);
    b.write(0xf41, 14);
    b.buttons(0);
    assert_eq!(b.read(0xf04), 1);
}

#[test]
fn lcd_split_memory_wiring_drive_and_readback() {
    let mut b = Bus::default();
    for a in [0xe00, 0xe12, 0xe28, 0xe48, 0xe10, 0xeb9] {
        b.write(a, 1);
    }
    assert_eq!(b.display(), vec![0; 520]);
    b.write(0xf71, 0);
    run_bus(&mut b, 1024);
    let on: Vec<_> = b
        .display()
        .iter()
        .enumerate()
        .filter(|(_, v)| **v == 1)
        .map(|(i, _)| i)
        .collect();
    assert_eq!(on, [0, 8, 16, 31, 512, 516]);
    b.write(0xf71, 12);
    run_bus(&mut b, 1024);
    assert_eq!(b.display(), vec![1; 520]);
    b.write(0xf71, 2);
    run_bus(&mut b, 1024);
    assert_eq!(b.display()[516], 0);
    assert_eq!(b.read(0xeb9), 1);
}

#[test]
fn buzzer_division_envelope_and_one_shot() {
    for (i, p) in [8, 10, 12, 14, 16, 20, 24, 28].into_iter().enumerate() {
        let mut b = Bus::default();
        b.write(0xf74, i as u8);
        b.write(0xf54, 7);
        let samples: Vec<_> = (0..p).flat_map(|_| b.tick()).collect();
        let high = [8, 8, 12, 12, 16, 16, 24, 24][i];
        assert_eq!(samples.iter().filter(|s| **s == 1).count(), high);
        assert_eq!(samples.iter().filter(|s| **s == -1).count(), p * 2 - high);
    }
    let mut b = Bus::default();
    b.write(0xf75, 8);
    assert_eq!(b.peek(0xf75), 8);
    run_bus(&mut b, 63);
    assert!(!b.sounding());
    run_bus(&mut b, 1);
    assert!(b.sounding());
    run_bus(&mut b, 1023);
    assert!(b.sounding());
    run_bus(&mut b, 1);
    assert!(!b.sounding());
    b.write(0xf54, 7);
    b.write(0xf75, 5);
    run_bus(&mut b, 2048 * 7);
    assert_eq!((0..8).flat_map(|_| b.tick()).filter(|s| *s == 1).count(), 1);
}

#[test]
fn supply_voltage_detection() {
    let mut b = Bus::default();
    assert_eq!(b.peek(0xf73), 8);
    for level in 0..4 {
        b.write(0xf73, 4 | level);
        assert_eq!(b.peek(0xf73) & 8, if level >= 2 { 8 } else { 0 });
    }
}

#[test]
fn halt_wakeup_and_watchdog() {
    let mut m = program(&[0xf48, 0xff8]);
    m.state.bus.write(0xf10, 1);
    m.run(1024 + 13);
    assert!(m.halted());
    m.run(1);
    assert_eq!(m.pc(), 0x102);
    assert!(!m.halted());
    let mut m = program(&[0xff8]);
    m.run(4 * HZ - 1);
    assert!(m.halted());
    assert_eq!(m.watchdog_resets(), 0);
    m.run(1);
    assert_eq!(m.pc(), 0x100);
    assert_eq!(m.watchdog_resets(), 1);
}

#[test]
fn invalid_opcodes_and_unmapped_fetch_stop_cleanly() {
    for op in [0xff9, 0xffa, 0xafa + 1, 0xf20] {
        let mut m = program(&[op]);
        m.run(12);
        assert!(!m.error().is_empty());
        assert_eq!(m.ticks(), 0);
    }
    let mut m = program(&[0xe58, 0x000]);
    m.run(11);
    assert!(m.error().contains("1800"));
}

#[test]
fn lcd_scans_one_common_every_64_ticks() {
    let mut b = Bus::default();
    b.write(0xf71, 0);
    b.write(0xe00, 3);
    run_bus(&mut b, 1);
    assert_eq!(b.segments(0), 1);
    b.write(0xe00, 2);
    run_bus(&mut b, 63);
    assert_eq!(b.segments(0), 1);
    assert_eq!(b.segments(1), 0);
    run_bus(&mut b, 1);
    assert_eq!(b.segments(1), 1);
    run_bus(&mut b, 959);
    assert_eq!(b.segments(0), 1);
    run_bus(&mut b, 1);
    assert_eq!(b.segments(0), 0);
    b.write(0xf71, 6);
    run_bus(&mut b, 127);
    assert_eq!(b.com(), 0);
    run_bus(&mut b, 1);
    assert_eq!(b.com(), 1);
    assert_eq!(b.segments(1), (1u64 << 40) - 1);
    assert_eq!(b.segments(8), 0);
}

#[test]
fn pop_f_restores_interrupt_enable_without_ei_delay() {
    let mut m = program(&[0xfda, 0xe09]);
    m.state.bus.write(0, 8);
    m.state.bus.write(0xf14, 1);
    m.buttons(1);
    m.run(5 + 12);
    assert_eq!(m.pc(), 0x106);
    assert_eq!(m.cpu().a, 0);
}

#[test]
fn every_glass_pixel_has_its_own_drive_line() {
    let mut b = Bus::default();
    b.write(0xf71, 0);
    for row in 0..16 {
        for col in 0..32 {
            let seg = match col {
                0..=7 => col,
                8..=15 => 9 + (col - 8),
                16..=23 => 29 + (23 - col),
                _ => 20 + (31 - col),
            };
            let address = 0xe00 + seg * 2 + if row >= 8 { 128 } else { 0 } + ((row & 4) >> 2);
            b.write(address, 1 << (row & 3));
            run_bus(&mut b, 1024);
            let pixels = b.display();
            assert_eq!(pixels[(32 * row + col) as usize], 1);
            assert_eq!(pixels.iter().filter(|&&v| v != 0).count(), 1);
            b.write(address, 0);
        }
    }
}

#[test]
fn warm_reset_keeps_ram_and_external_inputs() {
    let mut m = program(&[0xf44, 0xf48, 0xff8]);
    m.state.bus.write(0x27f, 13);
    m.state.bus.write(0xe4f, 9);
    m.buttons(5);
    m.run(100);
    m.reset();
    assert_eq!((m.cpu().flags & 12, m.pc(), m.halted()), (0, 0x100, false));
    assert_eq!(m.peek(0x27f), 13);
    assert_eq!(m.peek(0xe4f), 9);
    assert_eq!(m.peek(0xf71), 8);
    assert_eq!(m.peek(0xf40), 10);
}
