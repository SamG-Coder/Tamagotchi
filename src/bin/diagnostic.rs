use tamagotchi::{diagnostic, rom};
fn main() -> std::io::Result<()> {
    let dest = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/diagnostic.bin".to_string());
    std::fs::write(dest, rom::encode(&diagnostic::build()))
}
