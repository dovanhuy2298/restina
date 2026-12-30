//! Start with Windows, through the per-user `Run` registry key (no admin).

use core::mem::size_of;
use core::ptr::null_mut;

use restina::wide;
use windows_sys::core::w;
use windows_sys::Win32::System::LibraryLoader::GetModuleFileNameW;
use windows_sys::Win32::System::Registry::{RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ};

/// Windows limits `Run` commands to 260 characters, so this is ample. Keeping
/// the stack frame under 4 KB also avoids linking the stack-probe runtime,
/// which can more than double the executable.
const MAX_PATH_UNITS: usize = 512;

/// Points the `Run` entry at the current location of the executable.
///
/// Best effort: if this fails the app still works, it just won't autostart.
pub fn register() {
    let mut path = [0u16; MAX_PATH_UNITS];
    // SAFETY: the pointer and length describe `path`.
    let len = unsafe { GetModuleFileNameW(null_mut(), path.as_mut_ptr(), path.len() as u32) };
    let len = len as usize;
    // 0 is failure, a full buffer means the path was cut.
    if len == 0 || len >= path.len() {
        return;
    }

    let mut command = [0u16; MAX_PATH_UNITS + 3];
    let Some(units) = wide::quote(&mut command, &path[..len]) else {
        return;
    };
    // SAFETY: `command` holds `units` initialised UTF-16 units, NUL included;
    // the key and value names are static NUL-terminated strings.
    unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run"),
            w!("Restina"),
            REG_SZ,
            command.as_ptr().cast(),
            (units * size_of::<u16>()) as u32,
        );
    }
}
