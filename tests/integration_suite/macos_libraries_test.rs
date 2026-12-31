//! Purpose: A build for macOS runs on any Mac: it loads libraries of the
//! system only, never copies that Homebrew or `MacPorts` put on this computer.
#![cfg(target_os = "macos")]

use std::process::Command;

#[test]
fn the_program_loads_only_libraries_of_macos() {
    let output = Command::new("/usr/bin/otool")
        .args(["-L", env!("CARGO_BIN_EXE_ffm")])
        .output()
        .expect("otool comes with the C toolchain that links the program");
    assert!(output.status.success(), "otool failed");
    let text = String::from_utf8(output.stdout).expect("UTF-8 paths");
    // The first line names the program itself.
    let libraries: Vec<&str> = text.lines().skip(1).map(str::trim).collect();
    assert_ne!(libraries, Vec::<&str>::new(), "no libraries in: {text}");
    let foreign: Vec<&str> = libraries
        .into_iter()
        .filter(|path| !path.starts_with("/usr/lib/") && !path.starts_with("/System/"))
        .collect();
    assert_eq!(foreign, Vec::<&str>::new(), "missing on another Mac");
}
