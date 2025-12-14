use serde_json::Value;
use tokio::runtime::Runtime;
use crate::api::{check_test_exists, test_import, get_question_answer};
use crate::utils::write_log;
use crate::win_reg::{reg_read,reg_write};
use crate::file::get_js_exec_code;

pub(crate) async fn handle_exam_data(content:&str, id:&str, spid:&str, subject:&str, program:&str){
    let _content1 = content.as_bytes();
    let mac = crate::utils::get_mac_adr().unwrap_or_default();

    write_log(&"[+] handle_exam_data".to_string()).unwrap();
    write_log(&format!("[+] mac:{} ",mac)).unwrap();
    write_log(&format!("[+] id:{} ",id)).unwrap();
    write_log(&format!("[+] spid:{} ",spid)).unwrap();
    write_log(&format!("[+] subject:{} ",subject)).unwrap();
    write_log(&format!("[+] program:{} ",program)).unwrap();

    match check_test_exists(&mac,&id,&spid,&program,&subject).await {
        Ok(response) => {
            write_log(&format!("[+] 试题检查响应: {:?}", response)).unwrap();

            // 安全解析 code 字段（数值类型）
            let code = response.get("code")
                .and_then(|v| v.as_i64())
                .unwrap_or(-1); // 默认值用于标识字段缺失

            // 安全解析 data.exists  字段（布尔类型）
            let exists = response.get("data")
                .and_then(|d| d.get("exists"))
                .and_then(|v| v.as_bool())
                .unwrap_or(true); // 默认值表示假设试题已存在

            // 双重条件判断
            if code == 0 {
                if !exists {
                    // 仅当 code=0 且 exists=false 时触发上传
                    write_log("[+] 试题不存在，开始上传数据").unwrap();
                    match test_import(&mac,&content).await {
                        Ok(response) => {
                            write_log(&format!("[+] on_exam_data: {:?}", response)).unwrap();
                        }
                        Err(e) => {
                            write_log(&format!("[-] on_exam_data err: {:?}", e)).unwrap();
                        },
                    }
                } else {
                    write_log("[+] 试题已存在，无需上传").unwrap();
                }
            } else {
                write_log(&format!(
                    "[-] 接口异常 | code={} exists={}",
                    code, exists
                )).unwrap();
            }

        }
        Err(e) => {
            write_log(&format!("[-] check_test_exists err: {:?}", e)).unwrap();
        },
    }

}
pub(crate) async fn handle_get_answer(question_id: &str) -> Result<String, Box<dyn std::error::Error>> {
    let mac = crate::utils::get_mac_adr().unwrap_or_default();
    write_log(&format!("[+] handle_get_answer: {:?} mac: {}", question_id,mac)).unwrap();
    match get_question_answer(&mac, question_id).await {
        Ok(response) => {
            write_log(&format!("[+] get_question_answer: {:?}", response)).unwrap();
            if let Some(code) = response.get("code").and_then(|v| v.as_i64()) {
                if code == 0 {
                    if let Some(data) = response.get("data") {
                        if let Some(answer) = data.get("answer").and_then(|v| v.as_str()) {
                            let ret = format!("{}####{}", answer, question_id);
                            return Ok(ret);
                        }
                    }
                }
            }
            Err("Invalid response structure".into())
        }
        Err(e) => {
            write_log(&format!("[-] get_item_answer err: {:?}", e)).unwrap();
            Err(e.into())
        },
    }
}
type Callback = fn(msg:&str);

pub(crate) fn handle_payload(payload:&Value,cb:Callback){
    match payload.get("action").and_then(|a| a.as_str()) {
        Some("on_reload_exec_code") => {
            let result = get_js_exec_code();
            write_log(&format!("[*] [get_js_exec_code] : {}",result)).unwrap();
            cb(&format!("EXEC_CODE:{}", result));
        }
        Some("on_exam_data") => {
            let body = match payload.get("body").and_then( |b| b.as_object())  {
                Some(b) => b,
                None => {
                    write_log("[-] 无效 payload: body 字段缺失").unwrap();
                    return;
                }
            };
            let extract_str = |key: &str| -> Option<&str> {
                body.get(key).and_then( |v| v.as_str())
            };

            let (id, spid, subject, program, content) = (
                extract_str("id"),
                extract_str("spid"),
                extract_str("subject"),
                extract_str("program"),
                extract_str("content"),
            );

            if let (Some(id), Some(spid), Some(subject), Some(program), Some(content))
                = (id, spid, subject, program, content)
            {
                let rt = Runtime::new().expect("创建 Tokio 运行时失败");
                rt.block_on(async  {
                    handle_exam_data(content,id, spid, subject, program).await
                });
            } else {
                write_log("[-] payload 字段缺失或类型错误").unwrap();
            }
        }
        Some("on_get_answer") => {
            if let Some(question_id) = payload.get("body")
                .and_then(|b| b.get("questionId"))
                .and_then(|id| id.as_str())
            {
                write_log(&format!("[on_get_answer] : {}",question_id)).unwrap();
                let rt = Runtime::new().unwrap();
                let result = rt.block_on(handle_get_answer(&*question_id));
                match result {
                    Ok(answer) => {
                        write_log(&format!("[on_get_answer] Answer: {}",answer)).unwrap();
                        cb(&*answer);
                    },
                    Err(e) => {
                        write_log(&format!("[on_get_answer] err: {}",e)).unwrap();
                    },
                }
            }
        }
        
        Some("on_set_js_env") => {
            if let Some(render_frame_host_main) = payload.get("body")
                .and_then(|b| b.get("render_frame_host_main"))
                .and_then(|id| id.as_str())
            {
                let is_dev = reg_read("DEV".to_string());
                let is_debug = reg_read("DEBUG".to_string());
                if !is_debug.is_empty() && !is_dev.is_empty() && !render_frame_host_main.is_empty(){
                    write_log(&format!("[*] [ON SET val_render_frame_host_main] : {}",render_frame_host_main)).unwrap();
                    reg_write("val_render_frame_host_main".to_string(),render_frame_host_main.to_string());
                }
            }
        }
        //
        // Some("on_test_ack") => {
        //     if let Some(ack) = payload.get("body")
        //         .and_then(|b| b.get("ack"))
        //         .and_then(|id| id.as_str())
        //     {
        //         write_log(&format!("[on_test_ack] : {}",ack)).unwrap();
        //         cb(&ack);
        //     }
        // }
        _ => {},
    }
}