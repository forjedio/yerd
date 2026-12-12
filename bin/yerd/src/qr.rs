//! Terminal QR codes for URLs a phone should open (`yerd lan open`, `yerd lan
//! status`, `yerd tunnel status --qr`).
//!
//! Two modules per character cell, with half-block glyphs. Dark modules print
//! as spaces and light ones as blocks, so the code reads correctly on the dark
//! background most terminals use, the same choice as `qrencode -t UTF8`.
//! Phone cameras also read the inverted code a light terminal shows.

use qrcode::render::unicode::Dense1x2;
use qrcode::{EcLevel, QrCode};

/// `text` as a block of terminal lines, quiet zone included. `None` when the
/// text is too long for a QR code.
pub(crate) fn terminal(text: &str) -> Option<String> {
    let code = QrCode::with_error_correction_level(text, EcLevel::L).ok()?;
    Some(
        code.render::<Dense1x2>()
            .dark_color(Dense1x2::Light)
            .light_color(Dense1x2::Dark)
            .quiet_zone(true)
            .build(),
    )
}

/// [`terminal`] with every line indented by `indent` spaces, ready to print.
pub(crate) fn indented(text: &str, indent: usize) -> Option<String> {
    let pad = " ".repeat(indent);
    terminal(text).map(|block| {
        block
            .lines()
            .map(|line| format!("{pad}{line}"))
            .collect::<Vec<_>>()
            .join("\n")
    })
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
mod tests {
    use super::*;

    #[test]
    fn terminal_is_a_square_block_with_a_quiet_zone() {
        let block = terminal("http://192.168.1.42:7400").unwrap();
        let lines: Vec<&str> = block.lines().collect();
        let width = lines[0].chars().count();
        assert!(lines.iter().all(|l| l.chars().count() == width));
        assert_eq!(lines.len(), width.div_ceil(2));
        assert!(
            lines[0].chars().all(|c| c == '\u{2588}'),
            "the quiet zone prints as solid blocks: {:?}",
            lines[0]
        );
    }

    #[test]
    fn terminal_uses_only_half_block_glyphs() {
        let block = terminal("https://example.trycloudflare.com").unwrap();
        assert!(block
            .chars()
            .all(|c| matches!(c, ' ' | '\n' | '\u{2580}' | '\u{2584}' | '\u{2588}')));
    }

    #[test]
    fn indented_prefixes_every_line() {
        let block = indented("http://10.0.0.2:7401", 2).unwrap();
        assert!(block.lines().all(|l| l.starts_with("  ")));
    }

    #[test]
    fn terminal_is_none_for_text_too_long_to_encode() {
        assert!(terminal(&"x".repeat(5000)).is_none());
    }
}
