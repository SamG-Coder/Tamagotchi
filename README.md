<p align="center">
  <a href="https://samg-coder.github.io/Tamagotchi/"><img src="docs/launch.png" alt="Tamagotchi P1 hardware emulator — open in your browser" width="100%"></a>
</p>

<p align="center">
  <strong><a href="https://samg-coder.github.io/Tamagotchi/">Open emulator</a></strong> &nbsp; · &nbsp;
  <a href="#try-the-diagnostic">Controls</a> &nbsp; · &nbsp;
  <a href="docs/hardware.md">Hardware guide</a> &nbsp; · &nbsp;
  <a href="VALIDATION.md">Validation</a> &nbsp; · &nbsp;
  <a href="LICENSE">MIT license</a>
</p>

<p align="center">
  <a href="https://github.com/SamG-Coder/Tamagotchi/actions/workflows/pages.yml"><img src="https://github.com/SamG-Coder/Tamagotchi/actions/workflows/pages.yml/badge.svg?branch=main" alt="Test and publish"></a>
</p>

**Tamagotchi P1** emulates the Epson E0C6S46 chip inside the original 1996/97 device. The same Rust core runs natively and in the browser through WebAssembly. It clocks the 4-bit CPU at 32,768 Hz, scans the 32 × 16 LCD and generates the buzzer waveform.

## Try the diagnostic

[Open the emulator](https://samg-coder.github.io/Tamagotchi/) on a phone or computer. The robot on the LCD comes from a [small test program](src/diagnostic.rs) assembled in memory at startup. It runs on the emulated CPU, so you can try the hardware immediately without supplying a file.

| Shell button | Keyboard | What to try |
| :--- | :---: | :--- |
| Left | <kbd>A</kbd> | Cycle through the robot, checkerboard, solid and blank screens. |
| Middle | <kbd>B</kbd> | Listen to the eight buzzer pitches, one press at a time. |
| Right | <kbd>C</kbd> | Move the active icon around the LCD. |

Press <kbd>Space</kbd> to pause, <kbd>M</kbd> to mute or <kbd>I</kbd> to open the inspector. The toolbar also offers reset, speed control from 0.5× to 16×, and save files. For an offline copy, open **? → Download offline app** and keep the single `Tamagotchi.html` file.

## Load your own firmware

**No commercial firmware is included.** Select **Load ROM** or drop an uncompressed P1 image onto the emulator. The browser reads your file locally and keeps it in memory for the session. The three buttons then drive the P1 input pins.

- **9,216 bytes** for packed 12-bit instructions, or **12,288 bytes** for padded words in either byte order. See the [format guide](docs/hardware.md#firmware).
- **Save before you close the tab.** Use the disk menu to download a `.sav` file. A save contains machine state and a checksum. Load the same firmware before choosing **Restore state**.
- **Return to the diagnostic** from the disk menu. Switching firmware starts a fresh machine.

## Follow a button press

Open **Inspector**, select **RAM 000** and press **A** once. The first digit at address `000` changes from `0` to `1` as the diagnostic switches to the checkerboard. Press **B** and **C** to change the next two digits. Use **Step** to finish an instruction or **+1 tick** to advance one oscillator cycle.

[![The running robot diagnostic alongside processor registers, interrupt counts, buzzer state and memory](docs/inspector.png)](https://samg-coder.github.io/Tamagotchi/)

The [hardware guide](docs/hardware.md) covers interrupts, the watchdog, LCD routing, sound and pin traces. The [validation report](VALIDATION.md) records the CPU reference comparison and 512 native versus WebAssembly checkpoints. **A 1:1 match to physical P1 hardware is still unverified.** The open questions include interrupt timing, LCD response and piezo acoustics.

## Build locally

Install Rust with edition 2024 support and Python 3. The [Pages workflow](.github/workflows/pages.yml) builds from the locked dependencies on Linux. On Windows, run these commands in PowerShell from the repository root.

```powershell
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
.\build.ps1
```

Open `Tamagotchi.html` directly, or serve the same files as GitHub Pages and visit [localhost](http://127.0.0.1:8080/).

```powershell
python -m http.server 8080 --bind 127.0.0.1 --directory _site
```

<details>
<summary><strong>Run the tests</strong></summary>

The native tests run with Cargo alone. Build the browser app before running the WebAssembly and browser tests. These require Node.js 22.7 or newer and Python Playwright with Chromium.

```powershell
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
node tests/wasm.mjs
python -m pip install playwright
python -m playwright install chromium
python tools/browser_test.py
```

Set `CHROMIUM` to use an existing browser executable. To exercise a hosted build, set `P1_TEST_URL` to the full URL including the trailing slash. The test generates a temporary diagnostic fixture for the file picker.

</details>

## License

The emulator and its diagnostic are available under the [MIT license](LICENSE). [DM Sans](web/DM-Sans-LICENSE.txt) and [Fredoka](web/Fredoka-LICENSE.txt) retain their SIL Open Font Licenses.

This is an independent project unaffiliated with Bandai. Tamagotchi is a trademark of Bandai. The project license does not cover third-party firmware or trademarks.
