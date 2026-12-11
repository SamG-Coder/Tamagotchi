//! Deterministic stimuli for the native / WASM comparison in tests/wasm.mjs.
use tamagotchi::{Machine, diagnostic};
fn main() {
    let mut m = Machine::from_words(diagnostic::build());
    let mut random = 773u32;
    for i in 0..512 {
        random = random.wrapping_mul(1664525).wrapping_add(1013904223);
        let count = (random >> 16) % 7001 + 1;
        let key = if i % 3 == 0 {
            1 << ((random >> 12) % 3)
        } else {
            0
        };
        m.buttons(key);
        let audio = m.run_audio(count);
        assert!(m.error().is_empty());
        let audio: Vec<u8> = audio.iter().map(|&v| v as u8).collect();
        println!(
            "{count},{key},{},{},{}",
            crc32fast::hash(&m.save()),
            crc32fast::hash(&m.lcd()),
            crc32fast::hash(&audio)
        );
    }
}
