use crate::utils::write_log;
mod frida_device_attach;
mod process;
mod inject_dll;
mod network;
mod utils;
mod api;
mod win_reg;
mod exam;
mod file;

use clap::Parser;
use crate::win_reg::{is_dev_dll_mode, is_dev_mode,debug_log,uid_save,reg_read };
use windows::Win32::System::Console::GetConsoleWindow;
use windows::{
    Win32::UI::WindowsAndMessaging::*,
};

#[derive(Parser)]
#[command(about = "Frida device attachment tool")]
struct Args {
    /// Target process ID
    pid: u32,
}


fn main() {
    let args = Args::parse();

    let is_dev = is_dev_mode();
    let is_dev_dll = is_dev_dll_mode();
    let debug_log = debug_log();
    
    write_log(&format!("[+] is_dev: {}", is_dev)).unwrap();
    write_log(&format!("[+] is_dev_dll: {}", is_dev_dll)).unwrap();
    write_log(&format!("[+] debug_log: {}", debug_log)).unwrap();
    let is_debug = reg_read("DEBUG".to_string());
    write_log(&format!("[+] is_debug: {}", is_debug)).unwrap();

    write_log(&format!("[+] Attaching to PID: {}", args.pid)).unwrap();
    frida_device_attach::run(args.pid);
}
