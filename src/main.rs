//! Entry point. `no_std` and `no_main` keep the executable tiny.

#![no_std]
#![no_main]
#![windows_subsystem = "windows"] // no console window

#[cfg(not(all(windows, target_env = "gnu")))]
compile_error!(
    "build with `--target x86_64-pc-windows-gnu`, or run `docker build --output=dist .`"
);

#[cfg(all(windows, target_env = "gnu"))]
mod app;
#[cfg(all(windows, target_env = "gnu"))]
mod startup;
#[cfg(all(windows, target_env = "gnu"))]
mod tray;

#[cfg(all(windows, target_env = "gnu"))]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    // SAFETY: no preconditions; never returns.
    unsafe { windows_sys::Win32::System::Threading::ExitProcess(1) }
}

/// Called by the C runtime that MinGW links in.
#[cfg(all(windows, target_env = "gnu"))]
#[no_mangle]
pub extern "C" fn main(_argc: i32, _argv: *const *const u8) -> i32 {
    app::run()
}
