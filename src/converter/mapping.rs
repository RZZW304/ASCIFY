//! Brightness-to-character mapping.

/// Map a brightness value (0..=255) to an index into the alphabet.
/// index 0 = darkest char, index (count-1) = brightest char.
/// When reverse is true, the mapping is inverted.
pub fn brightness_to_index(lum: u8, count: usize, reverse: bool) -> usize {
    let count = count.max(1);
    // Divide 0..=255 into `count` buckets.
    let bucket = 256 / count;
    let mut idx = (lum as usize) / bucket;
    if idx >= count {
        idx = count - 1;
    }
    if reverse {
        idx = count - 1 - idx;
    }
    idx
}

/// Split an ASCII frame into monochrome rows (no color info).
pub fn frame_to_monochrome_text(frame: &crate::converter::AsciiFrame) -> String {
    frame.rows.join("\n")
}
