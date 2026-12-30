//! Everything you may want to customise. Rebuild after editing.

/// Minutes between two reminders.
pub const INTERVAL_MINUTES: u32 = 60;

/// Notification title (at most 63 UTF-16 units; longer text is cut).
pub const TITLE: &str = "Cho mắt nghỉ chút nào";

/// Notification body (at most 255 UTF-16 units; longer text is cut).
pub const BODY: &str = "Bạn đã dùng máy thêm 1 giờ. Đứng dậy, nhìn ra xa vài phút nhé.";

/// Text shown when hovering the tray icon (at most 127 UTF-16 units).
pub const TOOLTIP: &str = "Restina – nhắc nghỉ mắt";

#[cfg(test)]
mod tests {
    use super::*;

    fn units(s: &str) -> usize {
        s.encode_utf16().count()
    }

    #[test]
    fn texts_fit_the_win32_buffers() {
        assert!(units(TITLE) <= 63);
        assert!(units(BODY) <= 255);
        assert!(units(TOOLTIP) <= 127);
    }

    #[test]
    fn interval_fits_a_win32_timer() {
        assert!(INTERVAL_MINUTES > 0);
        let ms = INTERVAL_MINUTES.checked_mul(60_000).expect("overflow");
        assert!(ms <= i32::MAX as u32); // USER_TIMER_MAXIMUM
    }
}
