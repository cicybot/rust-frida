use std::process::Command;
use std::{io, env};
use crate::win_reg::{debug_log};
use std::path::PathBuf;

pub fn get_process_details(pid: u32) -> io::Result<(String, Vec<String>)> {
    let output = Command::new("wmic")
        .args(&["process", "where", &format!("ProcessId={}", pid), "get",
            "CommandLine,CreationDate,ExecutablePath", "/format:list"])
        .output()?;

    if !output.status.success() {
        return Err(io::Error::new(io::ErrorKind::Other, "Failed to execute wmic"));
    }

    let info = String::from_utf8_lossy(&output.stdout).to_string();
    Ok((info, vec![]))
}

pub fn get_processes_by_name(name: &str) -> io::Result<Vec<u32>> {

    let output = Command::new("wmic")
        .args(&["process", "where", &format!("name='{}'", name), "get", "ProcessId", "/format:list"])
        .output()?;

    if !output.status.success() {
        return Err(io::Error::new(io::ErrorKind::Other, "Failed to execute wmic"));
    }

    let info = String::from_utf8_lossy(&output.stdout);
    let mut pids = Vec::new();

    for line in info.lines() {
        if line.starts_with("ProcessId=") {
            if let Ok(pid) = line.trim_start_matches("ProcessId=").trim().parse() {
                pids.push(pid);
            }
        }
    }

    Ok(pids)
}

pub fn get_main_bluebook_processes() -> io::Result<(Vec<(u32, String)>, Vec<u32>)> {
    let mut main_processes = Vec::new();

    // Get all Bluebook.exe processes
    let all_pids = get_processes_by_name("Bluebook.exe")?;

    for pid in &all_pids {
        match get_process_details(*pid) {
            Ok((details, _)) => {
                // Parse the details to extract ExecutablePath
                let mut executable_path = None;
                let mut is_main_process = false;

                for line in details.lines() {
                    if line.starts_with("CommandLine=") && !line.contains("--type=") {
                        is_main_process = true;
                    }
                    if line.starts_with("ExecutablePath=") {
                        executable_path = Some(line.trim_start_matches("ExecutablePath=").trim().to_string());
                    }
                }

                if is_main_process {
                    if let Some(path) = executable_path {
                        main_processes.push((*pid, path));
                    }
                }
            }
            Err(e) => eprintln!("Error getting details for PID {}: {}", pid, e),
        }
    }

    Ok((main_processes, all_pids))
}

fn get_bluebook_path() -> PathBuf {
    let mut path = PathBuf::from(env::var("APPDATA").unwrap());
    path.pop();
    path.push("Local");
    path.push("Programs");
    path.push("bluebook");
    path.push("Bluebook.exe");
    path
}

pub(crate) fn get_main_bluebook_processes_pid() -> io::Result<u32> {
    let mut started = false;
    loop {
        let (main_processes, _) = get_main_bluebook_processes()?;
        if !main_processes.is_empty() {
            return Ok(main_processes[0].0);
        }else{
            if !started {
                let bluebook_path = get_bluebook_path();
                //println!("Bluebook path: {}", bluebook_path.display());
                //println!("Starting Bluebook from: {}", bluebook_path.display());
                
                match Command::new("cmd")
                .args(&["/C", "start", "", bluebook_path.to_str().unwrap()])
                .spawn() {
                    Ok(_) => {},
                    Err(e) => eprintln!("Failed to start Bluebook: {}", e),
                }
                started = true;
            } else {
                if debug_log() {
                    println!("[-] no pid found!")
                }
            }
        }        
        //thread::sleep(Duration::from_micros(500));
    }
}
