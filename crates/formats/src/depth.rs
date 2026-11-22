// SPDX-License-Identifier: MIT OR Apache-2.0
//! How deep a line of the published language nests objects and lists: the bound that every reader of the crate holds, and how a line's depth is read.

/// How deep a line nests objects and lists at most, the line's own object counted; a reader may refuse a deeper one.
pub const DEPTH: usize = 64;

/// Returns how deep `line`, read as JSON text, nests objects and lists: the most braces and brackets that stand open at once outside a string.
pub(crate) fn levels(line: &str) -> usize {
    let (mut open, mut deepest) = (0_usize, 0_usize);
    let (mut in_text, mut escaped) = (false, false);
    for byte in line.bytes() {
        if in_text {
            match byte {
                _ if escaped => escaped = false,
                b'\\' => escaped = true,
                b'"' => in_text = false,
                _ => {}
            }
        } else {
            match byte {
                b'"' => in_text = true,
                b'{' | b'[' => {
                    open += 1;
                    deepest = deepest.max(open);
                }
                b'}' | b']' => open = open.saturating_sub(1),
                _ => {}
            }
        }
    }
    deepest
}
