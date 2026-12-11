//! P1 mask ROM exchange formats. Internally one u16 per 12-bit instruction.
pub const WORDS: usize = 6144;

pub fn decode(bytes: &[u8]) -> Result<Vec<u16>, String> {
    let words: Vec<_> = match bytes.len() {
        9216 => bytes
            .chunks_exact(3)
            .flat_map(|c| {
                [
                    (c[0] as u16) << 4 | (c[1] as u16) >> 4,
                    ((c[1] as u16 & 15) << 8) | c[2] as u16,
                ]
            })
            .collect(),
        12288 => {
            let can_le = bytes.chunks_exact(2).all(|c| c[1] < 16);
            let can_be = bytes.chunks_exact(2).all(|c| c[0] < 16);
            if !can_le && !can_be {
                return Err(
                    "ROM has values wider than 12 bits. Check its byte order and format.".into(),
                );
            }
            if can_le && can_be && bytes.chunks_exact(2).any(|c| c[0] != c[1]) {
                return Err("Ambiguous word order. Load a packed 9,216-byte ROM instead.".into());
            }
            bytes
                .chunks_exact(2)
                .map(|c| {
                    if can_le {
                        u16::from_le_bytes([c[0], c[1]])
                    } else {
                        u16::from_be_bytes([c[0], c[1]])
                    }
                })
                .collect()
        }
        n => {
            return Err(format!(
                "Expected 9,216 packed bytes or 12,288 padded bytes. Received {n}."
            ));
        }
    };
    if words.iter().all(|w| *w == words[0]) {
        return Err("Empty or constant ROM image.".into());
    }
    Ok(words)
}

pub fn encode(words: &[u16]) -> Vec<u8> {
    assert_eq!(words.len(), WORDS);
    assert!(words.iter().all(|&w| w < 4096));
    words
        .chunks_exact(2)
        .flat_map(|w| {
            [
                (w[0] >> 4) as u8,
                ((w[0] << 4) | (w[1] >> 8)) as u8,
                w[1] as u8,
            ]
        })
        .collect()
}
