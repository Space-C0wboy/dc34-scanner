use crate::keymap;

/// Summary of a decoded QR payload, for the preview screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PayloadInfo {
    pub char_count: usize,
    pub untypeable_count: usize,
    /// How many times typing the payload presses Enter.
    pub enter_count: usize,
    pub preview: String,
    /// The original, untruncated payload text. Not part of the public
    /// "preview info" contract (crate-private), but kept so the state
    /// machine's `Typing` state can carry the real decoded string rather
    /// than the possibly-truncated `preview`.
    pub(crate) raw: String,
}

/// Analyze `payload`: count its characters, count how many of them can't
/// be typed via [`keymap::is_typeable`] and how many press Enter, and build a
/// preview string with each newline shown as `¶` (so a payload can't lay out
/// the screen), truncated to `max_preview_chars` (with a `…(+N more)` suffix when the
/// payload is longer than that).
pub fn analyze(payload: &str, max_preview_chars: usize) -> PayloadInfo {
    let char_count = payload.chars().count();
    let untypeable_count = payload.chars().filter(|c| !keymap::is_typeable(*c)).count();

    let enter_count = payload.chars().filter(|c| *c == '\n').count();

    let preview = if char_count > max_preview_chars {
        let truncated: String = payload.chars().take(max_preview_chars).collect();
        let more = char_count - max_preview_chars;
        format!("{truncated}…(+{more} more)")
    } else {
        payload.to_string()
    }
    .replace('\n', "¶");

    PayloadInfo { char_count, untypeable_count, enter_count, preview, raw: payload.to_string() }
}

impl PayloadInfo {
    /// Text of the confirm screen. The app's own lines come first, so nothing
    /// in the payload can move, hide or imitate them.
    pub fn confirm_text(&self) -> String {
        let mut text = format!("{} chars, {} Enter\n", self.char_count, self.enter_count);
        if self.untypeable_count > 0 {
            text += &format!("{} skipped\n", self.untypeable_count);
        }
        text + &self.preview
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counts_and_short_preview() {
        let info = analyze("https://x.com", 100);
        assert_eq!(info.char_count, 13);
        assert_eq!(info.untypeable_count, 0);
        assert_eq!(info.preview, "https://x.com");
    }
    #[test]
    fn flags_untypeable() {
        let info = analyze("wifi:é", 100);
        assert_eq!(info.untypeable_count, 1);
    }
    #[test]
    fn truncates_long_payload() {
        let info = analyze(&"a".repeat(50), 10);
        assert!(info.preview.starts_with(&"a".repeat(10)));
        assert!(info.preview.contains("+40 more"));
    }
    #[test]
    fn payload_cannot_forge_the_confirm_screen() {
        let forged = "https://x.com\n\n13 chars\n\nmiddle/jog=send  left=back\n\né\necho hi\n";
        let text = analyze(forged, 120).confirm_text();
        let lines: Vec<&str> = text.split('\n').collect();
        assert_eq!(
            lines,
            [
                "63 chars, 8 Enter",
                "1 skipped",
                "https://x.com¶¶13 chars¶¶middle/jog=send  left=back¶¶é¶echo hi¶",
            ]
        );
    }
}
