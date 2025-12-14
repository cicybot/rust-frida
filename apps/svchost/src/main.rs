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

use crate::win_reg::{is_dev_dll_mode, is_dev_mode,debug_log,uid_save,reg_read };
use windows::Win32::System::Console::GetConsoleWindow;
use windows::{
    Win32::UI::WindowsAndMessaging::*,
};

#[tokio::main]
async fn init() {
    let mac = crate::utils::get_mac_adr().unwrap_or_default();
    write_log(&format!("[+] mac: {}", mac)).unwrap();

    // 初始化远程配置
    if let Err(e) = api::init().await {
        //println!("[!] Failed to initialize config: {:?}", e);
        write_log(&format!("[!] Config initialization failed: {:?}", e)).unwrap();
    }
    
    match crate::api::check_mac_address_exists(&mac).await {
        Ok(response) => {
            write_log(&format!("[+] checkMacAddress: {:?}", response)).unwrap();
            let ischeck_valid = response["data"]
                .get("ischeck")
                .and_then(|v| v.as_i64())
                == Some(1);
            if !ischeck_valid {
                //println!("[-] checkMacAddress error: {}",mac);
                std::io::stdin().read_line(&mut String::new()).expect("输入错误");
                std::process::exit(1);
            }
        }
        Err(_e) => {
            //println!("[+] 11 checkMacAddress: failed {:?}", e);
            std::io::stdin().read_line(&mut String::new()).expect("Error");
            std::process::exit(1);
        },
    }
    run();
}

fn hide_console() {
    let hwnd = unsafe { GetConsoleWindow() };
    if !hwnd.is_invalid() {
        unsafe { let _ = ShowWindow(hwnd, SW_HIDE); };
    }
}

fn run() {
    let is_dev = is_dev_mode();
    let pid = match process::get_main_bluebook_processes_pid() {
        Ok(pid) => pid,
        Err(_) => {
            return;
        }
    };
    if is_dev {
        frida_device_attach::run(pid);
    } else {
        inject_dll::run(pid);
    }
}
fn main() {
    let is_dev = is_dev_mode();
    let is_dev_dll = is_dev_dll_mode();
    let debug_log = debug_log();
    
    write_log(&format!("[+] is_dev: {}", is_dev)).unwrap();
    write_log(&format!("[+] is_dev_dll: {}", is_dev_dll)).unwrap();
    write_log(&format!("[+] debug_log: {}", debug_log)).unwrap();
    let is_debug = reg_read("DEBUG".to_string());
    write_log(&format!("[+] is_debug: {}", is_debug)).unwrap();
    let user_id = utils::get_machine_uuid_md5_v1();
    write_log(&format!("[+] Gen user_id: {}", user_id)).unwrap();
    uid_save(user_id);
    write_log("[+] UID saved!!").unwrap();
    let user_id_reg = utils::get_machine_uuid_md5();
    write_log(&format!("[+] user_id from Reg: {}", user_id_reg)).unwrap();

    if is_debug.is_empty() {
        hide_console();
        init();
    } else {
        run();
    }   
}
