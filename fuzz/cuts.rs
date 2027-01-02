/// Whether a hex colour is cut inside a letter: `#é1` lower-cased has four bytes, and its second
/// channel would begin in the middle of `é`. Both crates panic there, by contract; `tests/` compares
/// the panics, and here such a text is passed over.
pub fn inside_a_letter(text: &str) -> bool {
    let lower = text.to_lowercase();
    let cuts: &[usize] = match lower.len() {
        4 => &[1, 2, 3],
        7 => &[1, 3, 5],
        _ => &[],
    };
    lower.starts_with('#') && cuts.iter().any(|&at| !lower.is_char_boundary(at))
}
