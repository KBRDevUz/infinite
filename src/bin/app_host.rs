//! Minimal desktop application host. The compiler, CLI, shell, installer,
//! registry and source packages are not reachable from this entry point.
#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

#[cfg(target_os = "macos")]
std::arch::global_asm!(
    ".section __TEXT,__const",
    ".p2align 4",
    ".globl _inf_mac_gui_slot",
    "_inf_mac_gui_slot:",
    ".ascii \"INF_MAC_GUI_PAYLOAD_SLOT_V2!\"",
    ".zero 2129996"
);
#[cfg(target_os = "macos")]
unsafe extern "C" {
    static inf_mac_gui_slot:
        [u8; infinite::app_image::MAC_SLOT_CAP + infinite::app_image::MAC_SLOT_MARK.len()];
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    #[cfg(target_os = "macos")]
    let result = unsafe {
        let slot = &inf_mac_gui_slot[infinite::app_image::MAC_SLOT_MARK.len()..];
        infinite::app_image::run_mac_slot(slot, &args)
    };
    #[cfg(not(target_os = "macos"))]
    let result = infinite::app_image::embedded();
    match result {
        Some(Ok(text)) => print!("{text}"),
        Some(Err(error)) => {
            eprintln!("error: {error}");
            std::process::exit(1);
        }
        None if args.as_slice() == ["--host-info"] => {
            println!("{}", infinite::app_image::HOST_MARKER)
        }
        None => {
            eprintln!("This is the INFINITE desktop runtime template, not a built application.");
            std::process::exit(1);
        }
    }
}
