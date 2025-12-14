use frida_gum::{self as gum, Backend, Script};
use gum::{Gum};
use lazy_static::lazy_static;
use crate::exam::{ handle_payload};
use crate::utils::{handle_script_inject, write_log};
use std::os::raw::{c_char, c_int};
use std::ffi::CStr;
use std::ffi::CString;


lazy_static! {
    static ref GUM: Gum = Gum::obtain();
}

#[no_mangle]
pub extern "C" fn recv_answer(msg: *const c_char, len: c_int) {
    if msg.is_null() {
        return;
    }
    let msg_str = unsafe { CStr::from_ptr(msg) }.to_string_lossy();
    println!("Received: {} (len={})", msg_str, len);
}
fn cb_answer(msg: &str) {
    let c_msg = CString::new(msg).unwrap();
    recv_answer(c_msg.as_ptr(), msg.len() as c_int);
}

fn callback(message: &str, _: &[u8]) {
    if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(message) {
        if let Some(payload) = parsed.get("payload") {
            handle_payload(payload,cb_answer)
        }
    }
}

pub(crate) fn init_hooks() {
    write_log("[+]====>>> init_hooks").unwrap();
    let func_ptr = recv_answer as *const ();
    let js_code = handle_script_inject();
    let modified_js_code = if js_code.contains("recv_answer_adr = '';") {
        js_code.replace("recv_answer_adr = '';", &format!("recv_answer_adr = '{:p}';", func_ptr))
    } else {
        js_code.to_string()
    };

    let backend = Backend::obtain_v8(&GUM);
    let script = Script::load(&backend, "script_app", modified_js_code, Some(callback)).unwrap();
    loop{
        script.run_event_loop();
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}