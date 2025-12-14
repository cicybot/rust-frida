use std::fs::OpenOptions;
use std::io::Write;
use std::time::{SystemTime, UNIX_EPOCH};
use crate::win_reg::{debug_log, is_dev_dll_mode, is_dev_mode, uid_get,reg_read};
use winreg::enums::*;
use winreg::{RegKey};
use chrono::{Local, DateTime};

use std::process::Command;
use std::{env, io};
use std::path::PathBuf;
use mac_address::get_mac_address;
use lazy_static::lazy_static;
use std::sync::Mutex;
use md5::{Md5, Digest};
use crate::file::get_js_script_init;
use crate::file::get_js_script_app;
use crate::file::get_base_dir;



// Windows 注册表访问标志
const KEY_WOW64_64KEY: u32 = 0x0100;

lazy_static! {
    static ref MAC_ADDRESS: Mutex<Option<String>> = Mutex::new(None);
}

fn get_payload() -> &'static str {
    let payload = include_str!("script_app.js");
    let is_dev = is_dev_mode();
    let result = get_js_script_app();
    if result.is_empty(){  
        write_log("[+] js_script_app from build in").unwrap();
        payload
    }else{
        write_log("[+] js_script_app from file").unwrap();
        // Convert String to &'static str by leaking (use with caution)
        Box::leak(result.into_boxed_str())
    }
}

pub(crate) fn handle_script_inject() -> String {
    let payload = get_payload();
    let script_init_source = include_str!("script_init.js");
    let is_dev = is_dev_mode();
    let modified_script = if payload.contains("const is_dev = false;") {
        if is_dev_dll_mode() || is_dev{
            let mut modified = payload.replace("const is_dev = false;", "const is_dev = true;");
            if is_dev{   
                let is_debug = reg_read("DEBUG".to_string());
                if !is_debug.is_empty() {
                    let val_render_frame_host_main = reg_read("val_render_frame_host_main".to_string());
                    if !val_render_frame_host_main.is_empty(){
                        modified = modified.replace("undefined : \"\"", &format!("undefined : \"{}\"", val_render_frame_host_main));
                    }
                }
            }
            modified
        }else{
            payload.to_string()
        }
    } else {
        payload.to_string()
    };
    let modified_script1 = if modified_script.contains("console.log(123)") {
        let result = get_js_script_init();
        if result.is_empty(){  
            write_log("[+] js_script_init from build in").unwrap();

            modified_script.replace("console.log(123)", script_init_source)
        }else{
            write_log("[+] js_script_init from file").unwrap();
            modified_script.replace("console.log(123)", &result)
        }
    } else {
        modified_script.to_string()
    };
    modified_script1
    // if is_dev{
    //     let recv_msg_func_ptr = recv_msg as *const ();
    //     let modified_js_code = if modified_script1.contains("recv_msg_adr = '';") {
    //         modified_script1.replace("recv_msg_adr = '';", &format!("recv_msg_adr = '{:p}';", recv_msg_func_ptr))
    //     } else {
    //         modified_script1
    //     };
    //     modified_js_code
    // } else {
    //     modified_script1
    // }
}

pub(crate) fn write_log(msg: &str) -> io::Result<()> {
    if debug_log() {
        let base_dir = get_base_dir();
        let mut logpath = PathBuf::from(base_dir);
        // let mut logpath = PathBuf::from(env::var("USERPROFILE").unwrap());
        logpath.push("app.log");
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(logpath)
            .expect("Failed to open log file");
        let now = Local::now();
        let formatted_time = now.format("%Y-%m-%d %H:%M:%S").to_string();
        println!("[{}] {}", formatted_time,msg);
        writeln!(file, "[{}] {}", formatted_time, msg)?;
    }
    Ok(())
}

pub(crate) fn get_mac_adr() -> Option<String> {
    let mut cache = MAC_ADDRESS.lock().unwrap();

    if cache.is_none() {
        *cache = match get_mac_address() {
            Ok(Some(mac)) => Some(mac.to_string()),
            Ok(None) => {
                eprintln!("No MAC address found");
                None
            }
            Err(e) => {
                eprintln!("Error getting MAC address: {}", e);
                None
            }
        };
    }

    cache.clone()
}

// pub fn get_machine_uuid() -> String {
//     // 尝试方法1: 从 Cryptography MachineGuid 获取
//     let uuid = get_machine_guid();
//     if uuid != "unknown" {
//         return uuid;
//     }

//     // 尝试方法2: 从 WMI 获取
//     // let uuid = get_wmi_uuid();
//     // if uuid != "unknown" {
//     //     return uuid;
//     // }

//     // 尝试方法3: 从 CKCL MachineGuid 获取
//     let uuid = get_ckcl_guid();
//     if uuid != "unknown" {
//         return uuid;
//     }

//     // 如果都失败了，使用 MAC 地址作为备选
//     get_mac_adr().unwrap_or_else(|| String::from("unknown"))
// }


pub fn get_machine_uuid() -> String {
    // 尝试方法1: 从 Cryptography MachineGuid 获取
    let machine_guid = get_machine_guid();
    //println!("[UUID DEBUG] MachineGuid (注册表): {}", machine_guid);
    if machine_guid != "unknown" {
        return machine_guid;
    }

    // 尝试方法2: 从 WMI 获取
    let wmi_uuid = get_wmi_uuid();
    println!("[UUID DEBUG] WMI UUID: {}", wmi_uuid);
    if wmi_uuid != "unknown" {
        return wmi_uuid;
    }

    // 尝试方法3: 从 CKCL MachineGuid 获取
    let ckcl_guid = get_ckcl_guid();
    println!("[UUID DEBUG] CKCL GUID (InstallDate): {}", ckcl_guid);
    if ckcl_guid != "unknown" {
        return ckcl_guid;
    }

    // 如果都失败了，使用 MAC 地址作为备选
    let mac_address = get_mac_adr().unwrap_or_else(|| String::from("unknown"));
    println!("[UUID DEBUG] MAC Address (备选): {}", mac_address);
    mac_address
}


pub fn get_machine_uuid_md5_v1() -> String {
    let uuid = get_machine_uuid();
    let input = format!("{}usjsyyss", uuid);
    let mut hasher = Md5::new();
    hasher.update(input.as_bytes());
    format!("{:x}", hasher.finalize())
}

pub fn get_machine_uuid_md5() -> String {
    let user_id = uid_get();
    user_id
}

pub fn get_machine_guid() -> String {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);

    // 尝试64位注册表访问 (类似C++版本的 KEY_WOW64_64KEY)
    match hklm.open_subkey_with_flags("SOFTWARE\\Microsoft\\Cryptography", KEY_READ | KEY_WOW64_64KEY) {
        Ok(key) => {
            match key.get_value("MachineGuid") {
                Ok(guid) => {
                    //println!("[UUID DEBUG] 成功从64位注册表获取MachineGuid: {}", guid);
                    return guid;
                },
                Err(e) => println!("[UUID DEBUG] 64位注册表读取MachineGuid失败: {}", e)
            }
        }
        Err(e) => println!("[UUID DEBUG] 64位注册表打开失败: {}", e)
    }

    // 回退到常规32位注册表访问
    match hklm.open_subkey("SOFTWARE\\Microsoft\\Cryptography") {
        Ok(key) => {
            match key.get_value("MachineGuid") {
                Ok(guid) => {
                    println!("[UUID DEBUG] 成功从32位注册表获取MachineGuid: {}", guid);
                    guid
                },
                Err(e) => {
                    println!("[UUID DEBUG] 32位注册表读取MachineGuid失败: {}", e);
                    String::from("unknown")
                }
            }
        }
        Err(e) => {
            println!("[UUID DEBUG] 32位注册表打开失败: {}", e);
            String::from("unknown")
        }
    }
}

pub fn get_wmi_uuid() -> String {
    let output = Command::new("wmic")
        .args(&["csproduct", "get", "UUID"])
        .output();

    match output {
        Ok(output) => {
            let stdout = String::from_utf8_lossy(&output.stdout);
            let lines: Vec<&str> = stdout.lines().collect();
            if lines.len() >= 2 {
                let uuid = lines[1].trim();
                if !uuid.is_empty() {
                    return uuid.to_string();
                }
            }
            String::from("unknown")
        }
        Err(_) => String::from("unknown")
    }
}

pub fn get_ckcl_guid() -> String {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    match hklm.open_subkey("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion") {
        Ok(key) => {
            match key.get_value("InstallDate") {
                Ok(guid) => guid,
                Err(_) => String::from("unknown")
            }
        }
        Err(_) => String::from("unknown")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_get_mac_adr() {
        if let Some(mac) = get_mac_adr() {
            println!("MAC Address: {}", mac);
            assert!(!mac.is_empty(), "MAC address should not be empty");
        } else {
            panic!("Failed to get MAC address");
        }
    }
}
