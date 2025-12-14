use std::os::raw::{c_char, c_int};
use std::ffi::CStr;
use std::ffi::CString;

#[no_mangle]
pub extern "C" fn recv_msg(msg: *const c_char, len: c_int) {
    if msg.is_null() {
        return;
    }
    let msg_str = unsafe { CStr::from_ptr(msg) }.to_string_lossy();
    println!("Received: {} (len={})", msg_str, len);
}

pub fn post_msg(msg: &str) {
    let recv_msg_func_ptr = recv_msg as *const ();
    println!("recv_msg_func_ptr: {:p}", recv_msg_func_ptr);

    let c_msg = CString::new(msg).unwrap();
    unsafe {
        recv_msg(c_msg.as_ptr(), msg.len() as i32);
    }
}
