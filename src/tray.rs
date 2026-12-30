//! The notification-area icon: reminder balloon and context menu.

use core::mem::{size_of, zeroed};
use core::ptr::null;

use restina::{config, wide};
use windows_sys::core::w;
use windows_sys::Win32::Foundation::{HWND, POINT};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// Sent to the window when the user interacts with the icon.
pub const WM_TRAY: u32 = WM_APP + 1;

/// Menu command: show a reminder right now.
pub const CMD_TEST: usize = 1;
/// Menu command: quit.
pub const CMD_EXIT: usize = 2;

const ICON_ID: u32 = 1;

/// Resource number of the icon in `assets/restina.rc.in`.
const APP_ICON: usize = 1;

fn icon_data(hwnd: HWND) -> NOTIFYICONDATAW {
    // SAFETY: NOTIFYICONDATAW is a plain C struct for which all-zero is valid.
    let mut data: NOTIFYICONDATAW = unsafe { zeroed() };
    data.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    data.hWnd = hwnd;
    data.uID = ICON_ID;
    data
}

/// Loads the app icon at the given system size (`SM_CXSMICON` or `SM_CXICON`).
fn load_icon(metric: SYSTEM_METRICS_INDEX) -> HICON {
    // SAFETY: resource ordinals are passed as pointers by convention
    // (MAKEINTRESOURCE); LR_SHARED lets the system cache and free the icon.
    unsafe {
        let size = GetSystemMetrics(metric);
        LoadImageW(
            GetModuleHandleW(null()),
            APP_ICON as *const u16,
            IMAGE_ICON,
            size,
            size,
            LR_SHARED,
        )
    }
}

/// Adds the icon to the notification area.
pub fn add(hwnd: HWND) {
    let mut data = icon_data(hwnd);
    data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    data.uCallbackMessage = WM_TRAY;
    wide::copy_truncated(&mut data.szTip, config::TOOLTIP);
    data.hIcon = load_icon(SM_CXSMICON);
    // SAFETY: `data` is fully initialised.
    unsafe { Shell_NotifyIconW(NIM_ADD, &data) };
}

/// Removes the icon.
pub fn remove(hwnd: HWND) {
    // SAFETY: `icon_data` returns a fully initialised struct.
    unsafe { Shell_NotifyIconW(NIM_DELETE, &icon_data(hwnd)) };
}

/// Shows the reminder. Windows 10 and later display it as a toast.
pub fn remind(hwnd: HWND) {
    let mut data = icon_data(hwnd);
    data.uFlags = NIF_INFO;
    data.dwInfoFlags = NIIF_USER | NIIF_LARGE_ICON;
    data.hBalloonIcon = load_icon(SM_CXICON);
    wide::copy_truncated(&mut data.szInfoTitle, config::TITLE);
    wide::copy_truncated(&mut data.szInfo, config::BODY);
    // SAFETY: `data` is fully initialised.
    unsafe { Shell_NotifyIconW(NIM_MODIFY, &data) };
}

/// Opens the context menu at the cursor. The choice arrives as `WM_COMMAND`.
pub fn show_menu(hwnd: HWND) {
    // SAFETY: the menu is created, used and destroyed here, on the thread that
    // owns `hwnd`; every string is static and NUL-terminated.
    unsafe {
        let menu = CreatePopupMenu();
        if menu.is_null() {
            return;
        }
        AppendMenuW(menu, MF_STRING, CMD_TEST, w!("Nhắc thử"));
        AppendMenuW(menu, MF_STRING, CMD_EXIT, w!("Thoát"));

        let mut cursor = POINT { x: 0, y: 0 };
        GetCursorPos(&mut cursor);
        // Without this the menu stays open when the user clicks elsewhere.
        SetForegroundWindow(hwnd);
        TrackPopupMenu(menu, TPM_RIGHTBUTTON, cursor.x, cursor.y, 0, hwnd, null());
        DestroyMenu(menu);
    }
}
