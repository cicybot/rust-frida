use std::collections::HashMap;
use serde_json::json;
use crate::network::HttpClient;
use once_cell::sync::Lazy;
use tokio::sync::RwLock;
use crate::utils::get_machine_uuid_md5;
use crate::utils::write_log;

const BASE_URL: &str = "https://eos.actorg.help/api/sat/import";
const CONFIG_URL: &str = "https://cb-beg.pages.dev/main.json";

// 使用 Lazy 和 RwLock 来存储动态获取的 BASE_URL_V1
static BASE_URL_V1: Lazy<RwLock<String>> = Lazy::new(|| {
    RwLock::new(String::from("https://sat.utq.cc/index/sat/"))  // 默认值
});

// 获取远程配置
async fn fetch_config() -> Result<(), Box<dyn std::error::Error>> {    
    let client = reqwest::Client::new();
    let response = client.get(CONFIG_URL).send().await?;
    let config: serde_json::Value = response.json().await?;
    if let Some(domain) = config["domain"].as_str() {
        let mut base_url = BASE_URL_V1.write().await;
        *base_url = format!("{}/index/sat/", domain.trim_end_matches('/'));        
        write_log(&format!("[+] Updated BASE_URL_V1 to: {}", *base_url)).unwrap();
    }
    
    Ok(())
}

// 获取当前的 BASE_URL_V1
async fn get_base_url_v1() -> String {
    BASE_URL_V1.read().await.clone()
}

// 初始化函数
pub async fn init() -> Result<(), Box<dyn std::error::Error>> {
    fetch_config().await?;
    Ok(())
}

//
// 判断mac地址接口(get)
// 返回参数
// {
// "code": 1,
// "data": {
// "ischeck": 1
// }
// }
pub(crate) async fn check_mac_address_exists(mac: &str) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
    let mut params = HashMap::new();
    params.insert("mac_address", mac);
    let http = HttpClient::new(&get_base_url_v1().await);
    let user_id = get_machine_uuid_md5();
    let response = http.get_with_query("checkMacAddressExists", &[
        ("mac_address", mac),
        ("userId", &user_id),
        ("ver", "pc")
    ])
        .await
        .map_err(|e| {
            Box::new(e) as Box<dyn std::error::Error>
        })?;
    //println!("[+] http request url:{}", http.get_with_query("checkMacAddressExists", &[("mac_address", mac), ("userId", &user_id), ("ver", "pc")]).await.unwrap().url());
    //println!("[+] checkMacAddressExists mac:{}, userId:{}", mac, user_id);
    let json_response: serde_json::Value = response.json().await?;
    Ok(json_response)
}

//
// 判断试题是否需要上传接口(get)
// 返回参数
// {
// "code": 0,
// "data": {
// "exists": true
// }
// }
pub(crate) async fn check_test_exists(mac: &str,id: &str,spid: &str,program: &str,subject: &str) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
    let http = HttpClient::new(&get_base_url_v1().await);
    let user_id = get_machine_uuid_md5();
    let response = http.get_with_query("checkTestExists", &[
        ("mac_address", mac),
        ("id", id),
        ("spid", spid),
        ("subject", subject),
        ("program", program),
        ("userId", &user_id),
        ("ver", "pc")
    ])
        .await
        .map_err(|e| {
            Box::new(e) as Box<dyn std::error::Error>
        })?;

    println!("[+] checkTestExists mac:{}, userId:{}", mac, user_id);
    let json_response: serde_json::Value = response.json().await?;
    Ok(json_response)
}

//
// 获取答案接口(get)
// 返回参数
// {
// "code": 0,
// "data": {
// "answer": "1# •"
// }
// }
pub(crate) async fn get_question_answer(mac: &str,question_id: &str) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
    let http = HttpClient::new(&get_base_url_v1().await);
    let user_id = get_machine_uuid_md5();
    let response = http.get_with_query("getQuestionAnswer", &[
        ("mac_address", mac),
        ("pc", "1"),
        ("question_id", question_id),
        ("userId", &user_id),
        ("ver", "pc")
    ])
        .await
        .map_err(|e| {
            Box::new(e) as Box<dyn std::error::Error>
        })?;

    println!("[+] getQuestionAnswer mac:{}, userId:{}", mac, user_id);
    let json_response: serde_json::Value = response.json().await?;
    Ok(json_response)
}
//
// 上传接口 (post)
// 返回参数
// {
// "code": 0,
// "msg": "数据导入成功"
// }
pub(crate) async fn test_import(mac: &str,json_exam:&str) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
    // 修复1：将字符串解析为 JSON 对象
    let parsed_json: serde_json::Value = serde_json::from_str(json_exam)
        .map_err(|e| {
            Box::new(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("JSON 解析失败: {}", e)
            )) as Box<dyn std::error::Error>
        })?;

    let user_id = get_machine_uuid_md5();
    let json_data = json!({
        "json": parsed_json,
        "mac_address": mac,
        "userId": user_id,
        "ver": "pc"
    });

    // 获取基础 URL 并替换路径
    let base_url = get_base_url_v1().await.replace("/index/sat/", "");
    let http = HttpClient::new(&base_url);
    println!("[+] test_import mac:{}, userId:{}", mac, user_id);
    let response = http.post_json("/index/import/import", &json_data)
        .await
        .map_err(|e| {
            Box::new(e) as Box<dyn std::error::Error>
        })?;

    let json_response: serde_json::Value = response.json().await?;
    Ok(json_response)
}

pub(crate) async fn mac_address(endpoint:&str,mac: &str) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
    let mut params = HashMap::new();
    let user_id = get_machine_uuid_md5();
    params.insert("mac_address", mac);
    params.insert("userId", &user_id);
    params.insert("ver", "pc");
    
    let http = HttpClient::new(BASE_URL);
    println!("[+] Sending request to endpoint: {}", endpoint);
    println!("[+] MAC address: {}, userId: {}", mac, user_id);

    let response = http.post_form(endpoint, params)
        .await
        .map_err(|e| {
            println!("[!] HTTP request failed: {:?}", e);
            Box::new(e) as Box<dyn std::error::Error>
        })?;

    let response_text = response.text().await.map_err(|e| {
        println!("[!] Failed to get response text: {:?}", e);
        Box::new(e) as Box<dyn std::error::Error>
    })?;

    println!("[+] Response text: {}", response_text);

    let json_response: serde_json::Value = serde_json::from_str(&response_text).map_err(|e| {
        println!("[!] JSON parsing failed: {:?}", e);
        Box::new(e) as Box<dyn std::error::Error>
    })?;

    Ok(json_response)
}


///
/// 返回参数为{"code":1,"msg":"获取成功","time":"1744102636","data":{"answer":"27|C"}}
///
pub(crate) async fn get_item_answer(mac: &str,item_id:&str) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
    let http = HttpClient::new(BASE_URL);
    let user_id = get_machine_uuid_md5();
    let response = http.get_with_query("/getItemAnswer", &[
        ("mac_address", mac),
        ("item_id", item_id),
        ("userId", &user_id),
        ("ver", "pc")
    ])
        .await
        .map_err(|e| {
            Box::new(e) as Box<dyn std::error::Error>
        })?;

    println!("[+] get_item_answer mac:{}, userId:{}", mac, user_id);
    let json_response: serde_json::Value = response.json().await?;
    Ok(json_response)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn test_on_exam_data() {
        let content = r#"{"id": "data"}"#.as_bytes();
        let mac = crate::utils::get_mac_adr().unwrap_or_default();
        on_exam_data(&mac, content).await.expect("TODO: panic message");
    }
    #[tokio::test]
    async fn test_add_mac_address() {
        let mac = crate::utils::get_mac_adr().unwrap_or_default();
        match mac_address("/addMacAddress",&mac).await {
            Ok(response) => {
                println!("Response JSON: {:?}", response);
                assert!(response.get("code").is_some());
            }
            Err(e) => panic!("Request failed: {}", e),
        }
        match mac_address("/checkMacAddress",&mac).await {
            Ok(response) => {
                println!("Response JSON: {:?}", response);
                assert!(response.get("code").is_some());
            }
            Err(e) => panic!("Request failed: {}", e),
        }
    }
    #[tokio::test]
    async fn test_check_mac_address_exists() {
        let mac = crate::utils::get_mac_adr().unwrap_or_default();
        match check_mac_address_exists(&mac).await {
            Ok(response) => {
                println!("Response JSON: {:?}", response);
                assert!(response.get("code").is_some());
            }
            Err(e) => panic!("Request failed: {}", e),
        }
    }
    #[tokio::test]
    async fn test_check_test_exists() {
        let mac = crate::utils::get_mac_adr().unwrap_or_default();
        match check_test_exists(&mac,"1","2","3","4").await {
            Ok(response) => {
                println!("Response JSON: {:?}", response);
                assert!(response.get("code").is_some());
            }
            Err(e) => panic!("Request failed: {}", e),
        }
    }
    #[tokio::test]
    async fn test_check_test_import() {
        let mac = crate::utils::get_mac_adr().unwrap_or_default();
        match test_import(&mac,"1","2","3","4").await {
            Ok(response) => {
                println!("Response JSON: {:?}", response);
                assert!(response.get("code").is_some());
            }
            Err(e) => panic!("Request failed: {}", e),
        }
    }
    #[tokio::test]
    async fn test_get_question_answer() {
        let mac = crate::utils::get_mac_adr().unwrap_or_default();
        match get_question_answer(&mac,"1").await {
            Ok(response) => {
                println!("Response JSON: {:?}", response);
                assert!(response.get("code").is_some());
            }
            Err(e) => panic!("Request failed: {}", e),
        }
    }
}