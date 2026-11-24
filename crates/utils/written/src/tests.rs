// SPDX-License-Identifier: MIT OR Apache-2.0
//! The writing of bytes as text.

use crate::Written;

/// Text is written as it is, each character whole.
///
/// Scenario: the members are the empty bytes, `pkg/app.py`, and `café/ü.py`, whose letters take two bytes each in UTF-8; each is written.
///
/// Expected behavior:
/// - each is written as the text that its bytes are, unchanged.
#[test]
fn text_is_written_as_it_is() {
    for text in ["", "pkg/app.py", "café/ü.py"] {
        assert_eq!(Written(text.as_bytes()).to_string(), text, "{text}");
    }
}

/// A byte that is no UTF-8 is written as `\x` and its two hexadecimal digits in lower case, and the text around it as it is.
///
/// Scenario: the members are the bytes of `lo`, `0xff` and `ud`; one byte `0x80` alone; `é` cut after its first byte, `0xc3`, and followed by `x`; and `0xfe` then `0x0a`, a line feed.
///
/// Expected behavior:
/// - they are written `lo\xffud`, `\x80`, `\xc3x` and `\xfe` with the line feed after it.
#[test]
fn a_byte_that_is_no_utf_8_is_written_as_x_and_two_hexadecimal_digits() {
    let members: [(&[u8], &str); 4] = [
        (b"lo\xffud", "lo\\xffud"),
        (b"\x80", "\\x80"),
        (b"\xc3x", "\\xc3x"),
        (b"\xfe\n", "\\xfe\n"),
    ];

    for (bytes, written) in members {
        assert_eq!(Written(bytes).to_string(), written, "{written}");
    }
}

/// A backslash is written as two and a NUL as `\0`, so that bytes and the text that would spell them never read alike.
///
/// Scenario: the members are the text `lo\xffud`, whose backslash is a byte of the text; the bytes of `lo`, `0xff` and `ud`; a backslash alone; a NUL alone; and the text `\0`.
///
/// Expected behavior:
/// - they are written `lo\\xffud`, `lo\xffud`, `\\`, `\0` and `\\0`: no two alike.
#[test]
fn a_backslash_is_written_as_two_and_a_nul_as_backslash_zero() {
    let members: [(&[u8], &str); 5] = [
        (br"lo\xffud", r"lo\\xffud"),
        (b"lo\xffud", r"lo\xffud"),
        (b"\\", r"\\"),
        (b"\0", r"\0"),
        (br"\0", r"\\0"),
    ];

    for (bytes, written) in members {
        assert_eq!(Written(bytes).to_string(), written, "{written}");
    }
}
