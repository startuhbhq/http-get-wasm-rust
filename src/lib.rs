use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::{RequestInit, Request, RequestMode, Headers, Response, window};
use js_sys::Promise;
use serde::{Deserialize, Serialize};
use serde_wasm_bindgen::{from_value, to_value};
use wasm_bindgen::JsValue;
use std::collections::HashMap;

#[derive(Deserialize)]
struct HttpGetInput {
    url: String,
    headers: Option<HashMap<String, String>>,
    query: Option<HashMap<String, String>>,
}

#[derive(Serialize)]
struct HttpGetOutput {
    status: u16,
    body: serde_json::Value,
}

#[wasm_bindgen]
pub async fn up(input: JsValue) -> JsValue {
    let parsed: HttpGetInput = match from_value(input) {
        Ok(val) => val,
        Err(_) => {
            return to_value(&format!("Invalid input to http-get")).unwrap();
        }
    };

    // Construct final URL with query params
    let mut final_url = parsed.url.clone();
    if let Some(query) = &parsed.query {
        let query_string: String = query
            .iter()
            .map(|(k, v)| format!("{}={}", encode_uri_component(k), encode_uri_component(v)))
            .collect::<Vec<String>>()
            .join("&");

        if final_url.contains('?') {
            final_url.push_str(&format!("&{}", query_string));
        } else {
            final_url.push_str(&format!("?{}", query_string));
        }
    }

    let window = window().unwrap();

    // Prepare request options
    let mut opts = RequestInit::new();
    opts.method("GET");
    opts.mode(RequestMode::Cors);

    let request = Request::new_with_str_and_init(&final_url, &opts).unwrap();

    // Set headers if any
    if let Some(headers_map) = parsed.headers {
        let headers = request.headers();
        for (key, value) in headers_map.iter() {
            headers.set(key, value).unwrap();
        }
    }

    // Send request
    let resp_value = match JsFuture::from(window.fetch_with_request(&request)).await {
        Ok(v) => v,
        Err(e) => return to_value(&format!("Fetch failed: {:?}", e)).unwrap(),
    };

    let resp: Response = resp_value.dyn_into().unwrap();
    let status = resp.status();

    let text_promise: Promise = resp.text().unwrap();
    let text = JsFuture::from(text_promise).await.unwrap();
    let text_str = text.as_string().unwrap_or_else(|| "Invalid UTF-8".to_string());

    // Try to parse as JSON, fallback to string
    let body_json = serde_json::from_str(&text_str).unwrap_or_else(|_| serde_json::json!({ "raw": text_str }));

    let result = HttpGetOutput {
        status,
        body: body_json,
    };

    to_value(&result).unwrap()
}

#[wasm_bindgen]
pub fn down() {
    // No rollback needed
    web_sys::console::log_1(&"http-get: no down() needed.".into());
}

#[wasm_bindgen]
pub fn mock(_input: JsValue) -> JsValue {
    let mock = HttpGetOutput {
        status: 200,
        body: serde_json::json!({
            "message": "This is a mocked response from http-get"
        }),
    };

    to_value(&mock).unwrap()
}

// Helper for encoding query params
fn encode_uri_component(s: &str) -> String {
    js_sys::encode_uri_component(s).as_string().unwrap_or_default()
}
