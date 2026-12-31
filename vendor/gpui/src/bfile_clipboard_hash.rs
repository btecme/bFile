// bFile: process-independent within this build, nonpersistent change detection.
// DefaultHasher is not a stable wire format across Rust releases and is not
// used for security. Windows uses a bFile/std-v1 private format, so upstream
// SeaHash metadata is ignored while standard text and other formats survive.
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

pub(crate) fn text_hash(text: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    hasher.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bfile_clipboard_hash_repeats_for_identical_text() {
        for text in ["", "plain text", "line one\nline two", "naïve 日本語 🗂", "a\0b"] {
            assert_eq!(text_hash(text), text_hash(&text.to_owned()));
            assert_eq!(text_hash(text), text_hash(text));
        }
    }

    #[test]
    fn bfile_clipboard_hash_distinguishes_changes() {
        for (a, b) in [("", "x"), ("file", "File"), ("a\nb", "a\r\nb"), ("a", "a\0"), ("café", "cafe")] {
            assert_ne!(text_hash(a), text_hash(b));
        }
    }

    #[test]
    fn bfile_clipboard_hash_has_no_random_per_instance_seed() {
        let handles: Vec<_> = (0..8).map(|_| std::thread::spawn(|| text_hash("clipboard metadata"))).collect();
        let expected = text_hash("clipboard metadata");
        for handle in handles {
            assert_eq!(handle.join().unwrap(), expected);
        }
    }
}
