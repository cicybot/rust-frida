
mod utils;
mod network;
mod win_reg;
mod exam;
mod file;
mod api;
mod frida_script_load;
use crate::win_reg::{is_dev_dll_mode, is_dev_mode,debug_log };

use std::{env, io};
use std::path::PathBuf;
use std::fs::OpenOptions;
use std::io::Write;
use std::time::UNIX_EPOCH;
use std::time::SystemTime;

use std::thread;
use windows_sys::Win32::System::SystemServices::{DLL_PROCESS_ATTACH, DLL_PROCESS_DETACH};
use crate::utils::write_log;

fn init() {
    write_log("[+] [DLL] loaded").unwrap();
    thread::spawn(||{
        frida_script_load::init_hooks();
    });
}

#[no_mangle]
extern "system" fn DllMain(
    _hinst_dll: isize,
    fdw_reason: u32,
    _lp_reserved: *const (),
) -> bool {
    match fdw_reason {
        DLL_PROCESS_ATTACH => {
            init();
            true
        }
        DLL_PROCESS_DETACH => {
            true
        }
        _ => true,
    }
}

