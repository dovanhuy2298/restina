//! Embeds the icon and version information in the Windows executable.

use std::env::var;
use std::path::Path;
use std::process::Command;

const TEMPLATE: &str = "assets/restina.rc.in";

fn main() {
    println!("cargo:rerun-if-changed={TEMPLATE}");
    println!("cargo:rerun-if-changed=assets/restina.ico");

    // Nothing to embed for `cargo test --lib` on other systems.
    if var("CARGO_CFG_WINDOWS").is_err() || var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("gnu") {
        return;
    }

    let mut rc = std::fs::read_to_string(TEMPLATE).expect("cannot read the resource template");
    for part in ["MAJOR", "MINOR", "PATCH"] {
        rc = rc.replace(
            &format!("@{part}@"),
            &var(format!("CARGO_PKG_VERSION_{part}")).unwrap(),
        );
    }
    rc = rc.replace("@VERSION@", &var("CARGO_PKG_VERSION").unwrap());

    let out_dir = var("OUT_DIR").unwrap();
    let script = Path::new(&out_dir).join("restina.rc");
    let object = Path::new(&out_dir).join("restina.o");
    std::fs::write(&script, rc).expect("cannot write the resource script");

    // The prefixed name is used when cross-compiling, the plain one on Windows.
    let built = ["x86_64-w64-mingw32-windres", "windres"]
        .iter()
        .any(|windres| {
            Command::new(windres)
                .arg(&script)
                .arg(&object)
                .status()
                .is_ok_and(|status| status.success())
        });
    assert!(built, "windres failed or is missing; install MinGW-w64");
    println!("cargo:rustc-link-arg-bins={}", object.display());
}
