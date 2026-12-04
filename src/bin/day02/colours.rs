//! Shared by both parts: reading the program and each colour's place in the repeating pattern.

/// Marks bytes in `COLOUR_INDEX` that aren't a colour.
const NOT_A_COLOUR: u8 = u8::MAX;

/// Where each colour sits in the repeating pattern `roygbv`: r=0, o=1, y=2, g=3, b=4, v=5.
/// Looked up by the colour's byte; every other byte maps to `NOT_A_COLOUR`.
/// The `const` block runs at compile time, so the finished table is baked into the program.
const COLOUR_INDEX: [u8; 256] = {
    let mut table = [NOT_A_COLOUR; 256];
    table[b'r' as usize] = 0;
    table[b'o' as usize] = 1;
    table[b'y' as usize] = 2;
    table[b'g' as usize] = 3;
    table[b'b' as usize] = 4;
    table[b'v' as usize] = 5;
    table
};

/// Where a colour sits in `roygbv` (r=0 … v=5). Only meaningful for bytes `read_program` accepted.
pub fn index(colour: u8) -> u8 {
    COLOUR_INDEX[usize::from(colour)]
}

/// The program's instructions as bytes, after checking that every one is a colour.
pub fn read_program(input: &str) -> &[u8] {
    let program = input.trim().as_bytes();
    if let Some(&bad) = program
        .iter()
        .find(|&&colour| index(colour) == NOT_A_COLOUR)
    {
        panic!("unknown colour {:?}", bad as char);
    }
    program
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indexes_follow_the_pattern() {
        let indexes: Vec<u8> = b"roygbv".iter().map(|&colour| index(colour)).collect();
        assert_eq!(indexes, [0, 1, 2, 3, 4, 5]);
    }

    #[test]
    #[should_panic(expected = "unknown colour 'x'")]
    fn rejects_unknown_colours() {
        read_program("roxy");
    }
}
