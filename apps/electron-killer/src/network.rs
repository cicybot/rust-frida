use std::collections::HashMap;
use reqwest::{Client, Error, Response, multipart};
use serde::Serialize;

pub struct HttpClient {
    client: Client,
    base_url: String,
}

impl HttpClient {
    pub fn new(base_url: &str) -> Self {
        HttpClient {
            client: Client::new(),
            base_url: base_url.to_string(),
        }
    }

    pub async fn get_with_query<T: Serialize + ?Sized>(
        &self,
        endpoint: &str,
        query: &T,
    ) -> Result<Response, Error> {
        let url = format!("{}{}", self.base_url, endpoint);
        //println!("[+] Making GET request to: {}", url);
        let response = self.client.get(&url).query(query).send().await?;
        
        // 打印响应状态和内容
        let status = response.status();
        //println!("[+] Response status: {}", status);
        if !status.is_success() {
            //println!("[!] Error response status: {}", status);
        }
        
        Ok(response)
    }

    pub async fn post_json(
        &self,
        endpoint: &str,
        json_data: &impl Serialize,
    ) -> Result<Response, Error> {
        let url = format!("{}{}", self.base_url, endpoint);
        let request_body = serde_json::to_string(json_data).unwrap_or_default();
        println!("url:{}", url);
        println!("request json:{:?}", request_body);
        self.client.post(&url).json(&json_data).send().await
    }

    pub async fn post_form(
        &self,
        endpoint: &str,
        form_data: HashMap<&str, &str>,
    ) -> Result<Response, Error> {
        let url = format!("{}{}", self.base_url, endpoint);
        self.client.post(&url).form(&form_data).send().await
    }

    pub async fn upload_file_with_query<T: Serialize + ?Sized>(
        &self,
        endpoint: &str,
        query_params: &T,
        file_content: &[u8],
    ) -> Result<Response, Error> {
        let url = format!("{}{}", self.base_url, endpoint);
        let part = multipart::Part::bytes(file_content.to_vec())
            .file_name("file.json")
            .mime_str("application/json")?;
        let form = multipart::Form::new().part("file", part);
        let response = self.client
            .post(&url)
            .query(query_params)
            .multipart(form)
            .header("Accept", "application/json")
            .send()
            .await?;
        Ok(response)
    }
}
