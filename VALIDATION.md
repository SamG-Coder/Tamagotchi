# Tamagotchi P1 validation

[Open emulator](https://samg-coder.github.io/Tamagotchi/) · [Project overview](README.md) · [Hardware guide](docs/hardware.md)

## Local results

| Check | Observation |
| --- | --- |
| Rust | 25 tests passed, including decimal arithmetic, interrupts, HALT, watchdog, scan timing, all 512 LCD dots, timers, buzzer, snapshot replay and ROM parsing |
| Clock | A simulated minute plus a 2,048 tick settling period produced 480 serviced clock interrupts, no watchdog resets and a balanced stack |
| Instruction reference | 4,096 encodings checked. 4,022 defined encodings received 64 input states each, giving 257,408 cases. 4,014 opcode fingerprints matched MAME. Eight stack-pointer writes follow Epson instead. All 74 reserved encodings are rejected, including SLP |
| Native vs WebAssembly | 512 checkpoints over 1,776,431 ticks matched using CRC32 for state, scanned LCD and audio. 73 chunks had active audio. The WebAssembly instance reloaded a snapshot at every checkpoint |
| Browser | The standalone file ran in Chromium without HTTP requests. Tests exercised keyboard, pointer and emulated touch, nonzero Web Audio buffers, state download and restore, invalid and valid ROM loads, reset, stepping and layout at six viewport sizes. The modular app also booted from localhost |
| Signal tool | A replay at 32,768 ticks matched 908 rows. Changing the first BZ bit made comparison stop at the changed row |
| Static checks | Rust formatting and Clippy checks passed for the native project and the WASM library |

The automated suite uses the project’s diagnostic firmware. It has no dependency on a commercial ROM. Physical P1 timing and physical mobile hardware remain unverified. Browser audio was checked at the scheduled sample buffers. No microphone recording or listening comparison was performed.

## Independent CPU comparison

`tools/reference.py` compiles a temporary adapter around MAME's E0C6200 opcode handlers and dispatch with a flat RAM stub. Each test initializes registers, RAM, flags, optional PSET and PC according to a deterministic seed. A 32-bit FNV-style fingerprint includes the reported instruction cost, PC, new page, HALT, flags, A/B, SP, X/Y and all 640 RAM nibbles across the seeds. This isolates single instructions from the two implementations' schedulers and I/O. A matching hash does not validate interrupt races or electronic behavior.

The input files for the fingerprints were [e0c6200.cpp](https://github.com/mamedev/mame/blob/master/src/devices/cpu/e0c6200/e0c6200.cpp) and [e0c6200op.cpp](https://github.com/mamedev/mame/blob/master/src/devices/cpu/e0c6200/e0c6200op.cpp) by hap, under BSD-3-Clause. Only numeric fingerprints are bundled. To regenerate from a trusted MAME checkout, install clang++ and run `python tools/reference.py PATH_TO_MAME/src/devices/cpu/e0c6200`. The reference source SHA-256 values used for this run were

```text
92E7767DE63E26DDB60DB30EB8E527645BE5471C501EE1EA687CCDABB061F392  e0c6200.cpp
26A067CE9A0057B54E1C308D13E42776BF60852188841AD1E711D49FAA254F66  e0c6200op.cpp
```

The reference assigns FE0–FE3 to the low half of SP and FF0–FF3 to the high half. [Epson's core manual, printed page 56](https://download.epson-europe.com/pub/electronics-de/asmic/4bit/60family/62core_e.pdf#page=60) specifies FE0–FE3 for the high half and FF0–FF3 for the low half. The Rust implementation follows Epson. The test requires the exact set of eight disagreements and separately verifies each write against the manual. Recheck the fixture if the upstream core changes.

## Hardware references

* [Epson E0C6S46 Technical Manual](https://download.epson-europe.com/pub/electronics-de/asmic/4bit/62family/technicalmanual/tm_6s46.pdf) covers the program and data map, reset conditions, I/O, 32 Hz scanner, counters, sound and interrupts. The key sections are chapters 2, 4 and 6–11.
* [Epson E0C6200/6200A Core CPU Manual](https://download.epson-europe.com/pub/electronics-de/asmic/4bit/60family/62core_e.pdf) covers operand semantics, decimal behavior, bank rules and interrupt timing.
* [MAME handheld driver](https://github.com/mamedev/mame/blob/master/src/mame/handheld/hh_e0c6200.cpp) describes the P1 oscillator, active-low keys and R43 output.
* [TamaLIB hardware notes](https://github.com/jcrona/tamalib/blob/master/hw.c) document LCD routing and button assignments. The emulator is implemented in Rust and does not link TamaLIB or MAME.

The interface uses [DM Sans](https://github.com/google/fonts/tree/main/ofl/dmsans) and [Fredoka](https://github.com/google/fonts/tree/main/ofl/fredoka). The SIL Open Font Licenses are included under `web` and in the standalone file.
