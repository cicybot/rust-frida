use frida::{Frida, Message};
use std::sync::{Arc,Mutex, LazyLock};
use std::sync::atomic::{AtomicBool, Ordering};
use ctrlc;
use serde_json::json;
use crate::exam::{handle_payload};
use crate::utils::handle_script_inject;
use crate::utils::write_log;

lazy_static::lazy_static! {
    static ref ACK: Mutex<String> = Mutex::new(String::new());
}

static FRIDA: LazyLock<Frida> = LazyLock::new(|| unsafe { Frida::obtain() });


pub(crate) fn run(pid:u32) {
    let device_manager = frida::DeviceManager::obtain(&FRIDA);
    let local_device = device_manager.get_local_device();

    if let Ok(device) = local_device {
        let running = Arc::new(AtomicBool::new(true));
        let r = running.clone();

        ctrlc::set_handler(move || {
            r.store(false, Ordering::SeqCst);
        }).expect("Error setting Ctrl+C handler");
        
        println!("[*] Frida version: {}", Frida::version());
        println!("[*] Device name: {}", device.get_name());

        let session = device.attach(pid).unwrap();

        let js_code = handle_script_inject();

        let mut script_option = frida::ScriptOption::default();
        let mut script = match session.create_script(&*js_code, &mut script_option) {
            Ok(s) => s,
            Err(err) => {
                println!("{}", err);
                return;
            }
        };

        let msg_handler = script.handle_message(Handler);
        if let Err(err) = msg_handler {
            panic!("{:?}", err);
        }
        script.load().unwrap();
        println!("[*] Script loaded.");

        while running.load(Ordering::SeqCst) {
            let ack_value = {
                let ack = ACK.lock().unwrap();
                ack.clone() // Clone while holding the lock
            };
            if !ack_value.is_empty() {

                if let Err(e) = script.exports.call("on_ack", Some(json!([ack_value]))) {
                    println!("Failed to send ack: {}", e);
                }
                let mut ack = ACK.lock().unwrap();
                *ack = String::new();
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        println!("[*] Unloading script...");
        if let Err(e) = script.unload() {
            eprintln!("Script unload error: {}", e);
        }
        println!("[*] Detaching session...");
        if let Err(e) = session.detach() {
            eprintln!("Session detach error: {}", e);
        }
        println!("[*] Cleanup complete. Exiting.");
    }

}

struct Handler;

fn cb_answer(msg: &str) {
    let mut ack = ACK.lock().unwrap();
    *ack = msg.parse().unwrap();
}
impl frida::ScriptHandler for Handler {
    fn on_message(&mut self, message: &Message, _data: Option<Vec<u8>>) {
        match message {
            Message::Other(obj) => {
                if let Some(data_str) = obj.get("data").and_then(|v| v.as_str()) {
                    if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(data_str) {
                        if let Some(payload) = parsed.get("payload") {
                            handle_payload(payload,cb_answer)
                        }
                    }
                }
            }
            Message::Log(log_message) => {
                write_log(&format!("--------------------------------------\n{}",log_message.payload)).unwrap();
            }
            _ => {
                println!("-- {:?}", message)
            },
        }
    }
}
