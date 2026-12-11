# Tamagotchi P1 hardware guide

[Open emulator](https://samg-coder.github.io/Tamagotchi/) · [Project overview](../README.md) · [Validation](../VALIDATION.md)

## Firmware

The loader accepts uncompressed 6,144-word images in either of these layouts.

* **9,216 bytes** with two 12-bit words packed most significant bits first. Words `ABC DEF` are stored as `AB CD EF`.
* **12,288 bytes** with one right-aligned 12-bit word per 16-bit value, little or big endian. The high nibble must be zero. Ambiguous byte order and constant images are rejected.

The browser reads each file into memory locally. Loading a file makes no network request. Snapshots include the instruction phase, interrupt state, latches, LCD scan, timers and audio phase. A CRC32 check guards against file damage and selecting the wrong ROM. The ROM itself stays separate. A fresh browser session starts with the diagnostic. For other firmware, load the same image before restoring its state.

## Hardware model

| Component | Model |
| --- | --- |
| Program memory | Two banks, 6,144 × 12 bits, reset at 0100h, explicit faults on invalid fetches and reserved instructions |
| CPU | E0C6200 with PSET, banked jumps, page-local index increments, nibble stack, decimal arithmetic and 5, 7 or 12 tick instructions |
| Data | 640 four-bit RAM locations, 160 LCD nibbles in two blocks, mapped I/O and non-destructive inspection |
| Clock | 32,768 Hz OSC1, 256 Hz clock counter, 32/8/2/1 Hz flags, stopwatch divider pattern, programmable timer and watchdog |
| Interrupts | Six prioritized sources, read-to-clear factors, mask registers, EI and PSET deferral, HALT wake |
| LCD | 40 SEG by 16 COM, 32 Hz scan, 1/16 and 1/8 duty, on/off override and contrast register, P1 column routing and eight icon outputs |
| Input | Active-low K02, K01 and K00 for A, B and C. The key group detects a transition from a match to a mismatch |
| Sound | R43 direct and timed output, eight tone dividers, two shot lengths, eight envelope steps. Two signed samples per oscillator tick |
| Other I/O | Configurable battery threshold readout, port latches, pull-ups and idle-high serial input in internal clock mode |

`src/lib.rs` contains the oscillator and native/WASM interface. `src/cpu.rs` decodes and executes instructions. `src/bus.rs` contains peripheral logic. `src/diagnostic.rs` assembles the diagnostic in memory. The display interface returns 512 row-major bits as bytes followed by eight icon bytes. `peek` reads a register without acknowledging it. The browser uses the same machine as the native tests.

## Accuracy and remaining measurements

This is a digital emulation with instruction cycle counts. Physical P1 equivalence remains unverified. The tests used custom firmware and software reference data. A physical timing trace is still needed to validate the model. In particular the following assumptions matter when comparing to a physical board.

* Instruction effects commit on the last tick. Internal bus phases, analog oscillator startup, metastability and overlapping interrupt vector glitches are outside the model. Interrupt entry takes 12 ticks, or 14 on HALT wake. A request between clock edges can produce a different latency on silicon.
* The P1 model uses OSC1 only. OSC3 and voltage control writes retain their register values. They do not switch to a separate high-speed oscillator. Unconnected inputs idle high. External serial devices, the mask test interface and unrelated chip pin configurations are absent. Unmapped data reads return zero.
* Undefined power-up RAM and registers start deterministically. The contrast register starts at 8. The voltage detector uses ideal thresholds at a nominal 3,000 mV. There is no battery drain or analog settling model.
* Each LCD row samples the current RAM when its common is selected. The UI renders the latched bits. The physical liquid crystal response, electrode voltage waveforms, printed background and piezo acoustics have not been measured. The housing and icon artwork are original approximations. The primary icon connections use SEG8 and SEG28. Alternate mask wiring is unverified.
* The sound model uses the per-pitch pulse widths from Epson table 10.4.1 and rising edges from figure 10.5.1. The datasheet prose differs for some duty ratios. The CPU implements the instruction tables' zero flag behavior on RLC and RRC. The detailed prose differs. POP F restores I directly. Those details need bench confirmation.
* The browser stretches very brief taps to about 32 ms unless superseded by a later tap. Native button events are instantaneous. Browser playback resamples the digital waveform. The pin trace is independent of display and audio host timing.

## Comparing against hardware

The native tools accept a P1 image path or a dash for the diagnostic. This example prints instruction history, generates a one-second digital trace, then compares the output to that same trace as a repeatability check.

```powershell
cargo run --locked --bin trace -- - 250
cargo run --locked --bin pins -- - 32768 examples/buttons.csv | Set-Content -Encoding ascii replay.csv
cargo run --locked --bin pins -- - 32768 examples/buttons.csv replay.csv
```

For an independent comparison, supply the firmware corresponding to the capture and substitute the normalized physical CSV for `replay.csv`. Synchronize tick 0 to reset release. The input file has header `tick,pressed` with strictly increasing integer OSC1 ticks and a decimal pressed mask. A is 4, B is 2, C is 1 and 0 releases all buttons. The full mask takes effect before that tick. Supply a dash instead of the input file for no presses.

The expected signal file has header `half_tick,com,segments,bz`. Include the initial sample and one line per transition. Half-ticks count from zero at 65,536 Hz, COM is decimal, SEG is ten uppercase hexadecimal digits with SEG0 at bit 0, and BZ is 0 or 1. Convert analog LCD drives into logical lit bits before comparison. The tool compares rows exactly and reports the first discrepancy. It does not automatically align captures or compensate for drift. A repeatable software trace is useful for regression checks. A physical measurement is still required to establish the hardware match.

See [VALIDATION.md](../VALIDATION.md) for test results, reference details and decision points.
