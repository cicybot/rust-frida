use lazy_static::lazy_static;
use winreg::enums::*;
use winreg::RegKey;
use std::sync::Mutex;const REG_KEY_PATH: &str = r"App";


const DLL_DEV: &str = "DLL";
const DEV_MODE: &str = "DEV";
const DEBUG_LOG: &str = "LOG";

const UID_KEY: &str = "UID";

lazy_static! {
    static ref DEB_LOG_CACHE: Mutex<Option<bool>> = Mutex::new(None);
    static ref UID_CACHE: Mutex<Option<String>> = Mutex::new(None);
}

pub(crate) fn is_dev_dll_mode() -> bool {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    match hkcu.open_subkey(REG_KEY_PATH) {
        Ok(key) => match key.get_value::<String, _>(DLL_DEV) {
            Ok(value) => value == "1",
            Err(_) => false,
        },
        Err(_) => false,
    }
}
pub(crate) fn is_dev_mode() -> bool {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    match hkcu.open_subkey(REG_KEY_PATH) {
        Ok(key) => match key.get_value::<String, _>(DEV_MODE) {
            Ok(value) => value == "1",
            Err(_) => false,
        },
        Err(_) => false,
    }}

pub(crate) fn debug_log() -> bool {
    let mut cache = DEB_LOG_CACHE.lock().unwrap();
    if cache.is_none() {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        *cache = match hkcu.open_subkey(REG_KEY_PATH) {
            Ok(key) => match key.get_value::<String, _>(DEBUG_LOG) {
                Ok(value) => Option::from(value == "1"),
                Err(_) => Option::from(false),
            },
            Err(_) => Option::from(false),
        };
    }
    cache.clone().unwrap()
}


pub(crate) fn uid_save(msg: String) -> bool {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    
    // Clear the cache when saving a new UID
    let mut cache = UID_CACHE.lock().unwrap();
    *cache = None;
    
    match hkcu.create_subkey(REG_KEY_PATH) {
        Ok((key, _)) => {
            match key.set_value(UID_KEY, &msg) {
                Ok(()) => {
                    // Update cache with the new value
                    *cache = Some(msg);
                    true
                }
                Err(_) => false,
            }
        }
        Err(_) => false,
    }
}

pub(crate) fn uid_get() -> String {
    let mut cache = UID_CACHE.lock().unwrap();
    
    if cache.is_none() {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        *cache = match hkcu.open_subkey(REG_KEY_PATH) {
            Ok(key) => match key.get_value::<String, _>(UID_KEY) {
                Ok(value) => Some(value),
                Err(_) => Some(String::new()),
            },
            Err(_) => Some(String::new()),
        };
    }
    
    cache.clone().unwrap_or_default()
}


pub(crate) fn reg_read(key: String) -> String {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    match hkcu.open_subkey(REG_KEY_PATH) {
        Ok(subkey) => match subkey.get_value::<String, _>(&key) {
            Ok(value) => value,
            Err(_) => String::new(), // Return empty string on error
        },
        Err(_) => String::new(), // Return empty string on error
    }
}

pub(crate) fn reg_write(key: String, value: String) -> bool {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    match hkcu.create_subkey(REG_KEY_PATH) {
        Ok((subkey, _)) => match subkey.set_value(&key, &value) {
            Ok(()) => true,
            Err(_) => false,
        },
        Err(_) => false,
    }
}