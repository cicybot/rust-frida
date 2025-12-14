use std::env::current_exe;
use windows::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
use windows::Win32::System::Diagnostics::Debug::WriteProcessMemory;
use windows::Win32::System::LibraryLoader::{GetModuleHandleA, GetProcAddress};
use windows::Win32::System::Memory::{
    VirtualAllocEx, MEM_COMMIT, MEM_RESERVE, PAGE_READWRITE,
};
use windows::Win32::System::Threading::{CreateRemoteThread, OpenProcess,WaitForSingleObject, INFINITE, PROCESS_ALL_ACCESS, PROCESS_CREATE_THREAD, PROCESS_QUERY_INFORMATION, PROCESS_VM_OPERATION, PROCESS_VM_READ, PROCESS_VM_WRITE};
use windows::core::PCSTR;
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Module32First, Module32Next, MODULEENTRY32, TH32CS_SNAPMODULE,
};
use windows::core::Error;
use crate::file::is_file;
use crate::utils::write_log;

fn is_dll_loaded_in_process(pid: u32, dll_name: &str) -> Result<bool, Error> {
    // Create a snapshot of all modules in the specified process
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPMODULE, pid) }?;
    if snapshot == INVALID_HANDLE_VALUE {
        return Err(Error::from_win32());
    }

    let guard = scopeguard::guard(snapshot, |h| unsafe { CloseHandle(h).ok(); });

    let mut module_entry = MODULEENTRY32 {
        dwSize: std::mem::size_of::<MODULEENTRY32>() as u32,
        ..Default::default()
    };

    unsafe { Module32First(*guard, &mut module_entry) }?;

    // Convert the module name to UTF-16 for comparison
    let module_name_wide: Vec<u16> = module_entry.szModule
        .iter()
        .take_while(|&&c| c != 0) // Take until null terminator
        .map(|&c| c as u16)        // Convert i8 to u16
        .collect();

    let target_dll_name_wide: Vec<u16> = dll_name.encode_utf16().chain(std::iter::once(0)).collect();

    if module_name_wide == target_dll_name_wide[..target_dll_name_wide.len() - 1] {
        return Ok(true);
    }

    while unsafe { Module32Next(*guard, &mut module_entry) }.is_ok() {
        let module_name_wide: Vec<u16> = module_entry.szModule
            .iter()
            .take_while(|&&c| c != 0)
            .map(|&c| c as u16)
            .collect();

        if module_name_wide == target_dll_name_wide[..target_dll_name_wide.len() - 1] {
            return Ok(true);
        }
    }

    Ok(false)
}
/// 将 DLL 注入目标进程
fn inject_dll(pid: u32, dll_path: &str) -> Result<(), String> {
    // 1. 打开目标进程
    let process_handle = unsafe {
        OpenProcess(
            PROCESS_ALL_ACCESS
                | PROCESS_CREATE_THREAD
                | PROCESS_QUERY_INFORMATION
                | PROCESS_VM_OPERATION
                | PROCESS_VM_READ
                | PROCESS_VM_WRITE,
            false, // 不继承句柄
            pid,
        )
            .map_err(|e| format!("OpenProcess failed: {}", e))?
    };

    // 2. 在目标进程中分配内存
    let remote_memory = unsafe {
        VirtualAllocEx(
            process_handle,
            None,
            dll_path.len() + 1, // +1 用于 NULL 终止符
            MEM_COMMIT | MEM_RESERVE,
            PAGE_READWRITE,
        )

    };

    // 3. 将 DLL 路径写入目标进程
    let dll_path_bytes = dll_path.as_bytes();
    unsafe {
        WriteProcessMemory(
            process_handle,
            remote_memory,
            dll_path_bytes.as_ptr() as _,
            dll_path_bytes.len(),
            None,
        )
            .map_err(|e| format!("WriteProcessMemory failed: {}", e))?;
    }

    // 4. 获取 LoadLibraryA 地址
    let kernel32 = unsafe {
        GetModuleHandleA(PCSTR::from_raw("kernel32.dll\0".as_ptr()))
    }.map_err(|e| format!("GetModuleHandleA failed: {}", e))?;

    let load_library_name = PCSTR::from_raw(b"LoadLibraryA\0".as_ptr());
    let load_library_addr = unsafe {
        GetProcAddress(kernel32, load_library_name)
    }.ok_or("GetProcAddress(LoadLibraryA) failed")?;

    // 5. 创建远程线程调用 LoadLibraryA
    let thread_handle = unsafe {
        CreateRemoteThread(
            process_handle,
            None,
            0,
            Some(std::mem::transmute(load_library_addr)),
            Some(remote_memory),
            0,
            None,
        )
            .map_err(|e| format!("CreateRemoteThread failed: {}", e))?
    };

    // 6. 等待线程结束（可选）
    unsafe {
        WaitForSingleObject(thread_handle, INFINITE);
        CloseHandle(thread_handle).expect("TODO: panic message");
        CloseHandle(process_handle).expect("TODO: panic message");
    }

    Ok(())
}

pub(crate) fn run(target_pid:u32) {
    let dll_name = "crypto32.dll";
    let lib_path = current_exe().unwrap().parent().unwrap().join(dll_name);
    let mut lib_path_str = lib_path.to_str().unwrap().to_string();

    if !is_file(&*lib_path_str){
        lib_path_str = "C:\\Windows\\System32\\crypto32.dll".to_string();
    }

    if !is_file(&*lib_path_str){
        println!("测速失败 Ox2");
    }{
        write_log(&format!("[+] lib_path_str: {}", lib_path_str)).unwrap();
        write_log(&format!("[+] pid: {}", target_pid)).unwrap();
        
        match is_dll_loaded_in_process(target_pid, dll_name) {
            Ok(true) => {
                write_log("[-] Dll has injected!").unwrap();
                //println!("已经运行,2秒后自动关闭");
            },
            Ok(false) => {
                write_log("[-] Dll is injecting!").unwrap();

                if let Err(e) = inject_dll(target_pid, &*lib_path_str) {
                    write_log(&format!("[-] Injection failed: {:?}",e)).unwrap();
                    //println!("测速失败,即将重试");
                }else{
                    write_log("[-] Dll is injected!").unwrap();
                    //println!("测速成功,2秒后自动关闭");
                }
            },
            Err(e) => {
                write_log(&format!("[-] Failed to verify DLL injection: {:?}",e)).unwrap();
                std::thread::sleep(std::time::Duration::from_millis(500));
                run(target_pid);
            },
        }
    }
    //std::thread::sleep(std::time::Duration::from_millis(2000));
    //std::io::stdin().read_line(&mut String::new()).expect("Error")
}