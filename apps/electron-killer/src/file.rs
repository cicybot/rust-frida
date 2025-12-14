use std::fs;
use std::path::Path;
use std::path::PathBuf;
use std::env;

pub fn get_base_dir() -> PathBuf {
    std::env::current_exe()
        .expect("Failed to get current executable path")
        .parent()
        .expect("Failed to get parent directory of executable")
        .to_path_buf()
}

pub fn is_file(path: &str) -> bool {
    let path = Path::new(path);
    path.exists() && path.is_file()
}

pub fn get_file_content(file_path: String) -> String {
    fs::read_to_string(file_path).unwrap_or_default()
}

pub fn get_js_exec_code() -> String {
    let base_dir = get_base_dir();
    let mut path = PathBuf::from(base_dir);
    path.push("code.js");
    get_file_content(path.to_string_lossy().into_owned())
}

pub fn get_js_script_init() -> String {
    let base_dir = get_base_dir();
    let mut path = PathBuf::from(base_dir);
    path.push("script_init.js");
    get_file_content(path.to_string_lossy().into_owned())
}


pub fn get_js_script_app() -> String {
    let base_dir = get_base_dir();
    let mut path = PathBuf::from(base_dir);
    path.push("script_app.js");
    get_file_content(path.to_string_lossy().into_owned())
}