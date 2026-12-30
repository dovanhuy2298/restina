//! Allocation-free helpers for NUL-terminated UTF-16 buffers.

/// Copies `s` into `dst`, always NUL-terminated.
///
/// Text that does not fit is cut at a character boundary, so a surrogate pair
/// is never split.
pub fn copy_truncated(dst: &mut [u16], s: &str) {
    let Some(max) = dst.len().checked_sub(1) else {
        return;
    };
    let mut len = 0;
    for c in s.chars() {
        let end = len + c.len_utf16();
        if end > max {
            break;
        }
        len = end;
    }
    let text = s.encode_utf16().take(len);
    for (d, unit) in dst.iter_mut().zip(text.chain([0])) {
        *d = unit;
    }
}

/// Writes `"path"` followed by NUL into `dst`.
///
/// Returns the number of units written, including the NUL, or `None` if `dst`
/// is too small.
pub fn quote(dst: &mut [u16], path: &[u16]) -> Option<usize> {
    const QUOTE: u16 = b'"' as u16;

    let total = path.len() + 3;
    if dst.len() < total {
        return None;
    }
    let units = [QUOTE].into_iter().chain(path.iter().copied());
    for (d, unit) in dst.iter_mut().zip(units.chain([QUOTE, 0])) {
        *d = unit;
    }
    Some(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().collect()
    }

    #[test]
    fn copies_and_terminates() {
        let mut buf = [0xFFFF; 8];
        copy_truncated(&mut buf, "mắt");
        assert_eq!(buf[..4], wide("mắt\0"));
    }

    #[test]
    fn cuts_text_that_is_too_long() {
        let mut buf = [0xFFFF; 4];
        copy_truncated(&mut buf, "abcdef");
        assert_eq!(buf[..], wide("abc\0"));
    }

    #[test]
    fn never_splits_a_surrogate_pair() {
        let mut buf = [0xFFFF; 3];
        copy_truncated(&mut buf, "a👀");
        assert_eq!(buf[..2], wide("a\0"));
    }

    #[test]
    fn empty_buffer_is_left_alone() {
        copy_truncated(&mut [], "abc");
    }

    #[test]
    fn quotes_a_path() {
        let mut buf = [0xFFFF; 32];
        let len = quote(&mut buf, &wide(r"C:\Thư mục\a.exe")).unwrap();
        assert_eq!(buf[..len], wide("\"C:\\Thư mục\\a.exe\"\0"));
    }

    #[test]
    fn quote_needs_room_for_quotes_and_nul() {
        let path = wide("abc");
        assert_eq!(quote(&mut [0; 5], &path), None);
        assert_eq!(quote(&mut [0; 6], &path), Some(6));
    }
}
