//! Hidden window, timer and message loop.

use core::mem::zeroed;
use core::ptr::{null, null_mut};
use core::sync::atomic::{AtomicU32, Ordering};

use restina::config;
use windows_sys::core::w;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::{startup, tray};

const TIMER_ID: usize = 1;

/// Message Explorer broadcasts when a new taskbar is ready, for example after
/// it crashed. 0 until registered.
static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);

/// Runs the app until the user quits; returns the process exit code.
pub fn run() -> i32 {
    if already_running() {
        return 0;
    }
    startup::register();

    // SAFETY: plain Win32 calls with static strings, all made on this thread.
    let hwnd = unsafe {
        SetProcessDPIAware();
        TASKBAR_CREATED.store(
            RegisterWindowMessageW(w!("TaskbarCreated")),
            Ordering::Relaxed,
        );
        create_window()
    };
    if hwnd.is_null() {
        return 1;
    }

    tray::add(hwnd);

    // SAFETY: `hwnd` is a live window owned by this thread, and `msg` is a
    // plain C struct for which all-zero is valid.
    unsafe {
        if SetTimer(hwnd, TIMER_ID, config::INTERVAL_MINUTES * 60_000, None) == 0 {
            tray::remove(hwnd);
            return 1;
        }
        // GetMessageW blocks until there is work, so the app idles at 0% CPU.
        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            DispatchMessageW(&msg);
        }
    }
    0
}

/// Takes a per-session named mutex, held until the process ends.
fn already_running() -> bool {
    // SAFETY: the name is static; the handle is deliberately never closed.
    unsafe {
        CreateMutexW(null(), 0, w!("Local\\Restina"));
        GetLastError() == ERROR_ALREADY_EXISTS
    }
}

/// Creates the window that receives messages. It is never shown, but it is a
/// top-level window because message-only ones miss `TaskbarCreated`.
///
/// # Safety
///
/// Must be called once, on the thread that runs the message loop.
unsafe fn create_window() -> HWND {
    let class = w!("Restina");
    // SAFETY: WNDCLASSW may be all-zero; the strings are static and `wndproc`
    // has the required signature.
    unsafe {
        let mut wc: WNDCLASSW = zeroed();
        wc.lpfnWndProc = Some(wndproc);
        wc.hInstance = GetModuleHandleW(null());
        wc.lpszClassName = class;
        RegisterClassW(&wc);
        CreateWindowExW(
            0,
            class,
            class,
            0,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            wc.hInstance,
            null(),
        )
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_TIMER => tray::remind(hwnd),
        tray::WM_TRAY if lp as u32 == WM_RBUTTONUP => tray::show_menu(hwnd),
        WM_COMMAND => match wp & 0xFFFF {
            tray::CMD_TEST => tray::remind(hwnd),
            tray::CMD_EXIT => {
                // SAFETY: `hwnd` is the live window handling this message.
                unsafe { DestroyWindow(hwnd) };
            }
            _ => {}
        },
        WM_DESTROY => {
            tray::remove(hwnd);
            // SAFETY: no preconditions.
            unsafe { PostQuitMessage(0) };
        }
        _ if msg != 0 && msg == TASKBAR_CREATED.load(Ordering::Relaxed) => tray::add(hwnd),
        // SAFETY: forwards the arguments the system passed in.
        _ => return unsafe { DefWindowProcW(hwnd, msg, wp, lp) },
    }
    0
}
