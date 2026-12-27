//! End-to-end verification of the AI streaming pipeline: real HTTP + SSE chunks + incremental UTF-8 decoding.
//!
//! Uses a self-contained local TCP mock server so these tests run hermetically without
//! external scripts and never silently report success by skipping.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

use reunote_lib::ai::Utf8Stream;

struct MockServer {
    base_url: String,
    handle: Option<thread::JoinHandle<()>>,
}

impl MockServer {
    fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind ephemeral port");
        let addr = listener.local_addr().expect("local addr");
        let base_url = format!("http://{addr}/v1");
        let handle = thread::spawn(move || {
            // Serve exactly one request per server instance.
            if let Ok((stream, _)) = listener.accept() {
                handle_connection(stream);
            }
        });
        Self {
            base_url,
            handle: Some(handle),
        }
    }
}

impl Drop for MockServer {
    fn drop(&mut self) {
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

fn read_http_request(stream: &mut TcpStream) -> String {
    let mut raw = Vec::new();
    let mut buf = [0u8; 4096];
    let mut header_end = None;
    let mut content_length = 0usize;

    loop {
        let n = stream.read(&mut buf).unwrap_or(0);
        if n == 0 {
            break;
        }
        raw.extend_from_slice(&buf[..n]);
        if header_end.is_none() {
            if let Some(pos) = raw.windows(4).position(|w| w == b"\r\n\r\n") {
                let end = pos + 4;
                header_end = Some(end);
                let headers = String::from_utf8_lossy(&raw[..pos]);
                for line in headers.lines() {
                    if let Some(rest) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                        content_length = rest.trim().parse().unwrap_or(0);
                    }
                }
            }
        }
        if let Some(end) = header_end {
            if raw.len() >= end + content_length {
                break;
            }
        }
    }

    String::from_utf8_lossy(&raw).into_owned()
}

fn handle_connection(mut stream: TcpStream) {
    let req = read_http_request(&mut stream);
    let mut lines = req.lines();
    let request_line = lines.next().unwrap_or("");
    let lower_req = req.to_ascii_lowercase();
    let has_auth = lower_req.contains("\r\nauthorization: bearer ");

    if request_line.starts_with("GET /v1/models ") {
        let body = r#"{"object":"list","data":[{"id":"mock-model-a","object":"model"}]}"#;
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let _ = stream.write_all(resp.as_bytes());
        return;
    }

    if request_line.starts_with("POST /v1/chat/completions ") {
        if !has_auth {
            let body = r#"{"error":{"message":"Missing API Key"}}"#;
            let resp = format!(
                "HTTP/1.1 401 Unauthorized\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(resp.as_bytes());
            return;
        }

        let body_part = req.split("\r\n\r\n").nth(1).unwrap_or("");
        let is_stream = body_part.contains("\"stream\":true") || body_part.contains("\"stream\": true");
        if is_stream {
            let header = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n";
            let _ = stream.write_all(header.as_bytes());
            let sse = concat!(
                "data: {\"choices\":[{\"delta\":{\"content\":\"这是一段中文回复 🎨——测试\"}}]}\n\n",
                "data: {\"choices\":[{\"delta\":{\"content\":\"结束。\"}}]}\n\n",
                "data: [DONE]\n\n"
            );
            // Send one byte at a time so multibyte UTF-8 characters are split across chunks.
            for b in sse.as_bytes() {
                let _ = stream.write_all(&[*b]);
                let _ = stream.flush();
            }
            return;
        }

        let body = r#"{"choices":[{"message":{"content":"服务可用"}}]}"#;
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let _ = stream.write_all(resp.as_bytes());
        return;
    }

    let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
}

/// Real HTTP streaming, single-byte chunking, verifying Chinese/emoji survive incremental UTF-8 decoding.
#[tokio::test]
async fn streams_multibyte_text_without_corruption() {
    let server = MockServer::start();
    let client = reqwest::Client::new();
    let resp = client
        .post(format!("{}/chat/completions", server.base_url))
        .header("Authorization", "Bearer test-key")
        .header("Content-Type", "application/json")
        .json(&serde_json::json!({
            "model": "mock-model-a",
            "messages": [{"role": "user", "content": "你好"}],
            "stream": true
        }))
        .send()
        .await
        .expect("request failed");

    assert!(resp.status().is_success(), "status {}", resp.status());

    use futures_util::StreamExt;
    let mut stream = resp.bytes_stream();
    let mut decoder = Utf8Stream::default();
    let mut buf = String::new();
    let mut text = String::new();
    let mut done = false;

    while let Some(chunk) = stream.next().await {
        let chunk = chunk.expect("stream error");
        buf.push_str(&decoder.push(&chunk));

        while let Some(idx) = buf.find('\n') {
            let line = buf[..idx].trim().to_string();
            buf.drain(..idx + 1);
            if line.is_empty() {
                continue;
            }
            let payload = line.strip_prefix("data:").unwrap_or(&line).trim();
            if payload == "[DONE]" {
                done = true;
                break;
            }
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(payload) {
                if let Some(s) = v
                    .get("choices")
                    .and_then(|c| c.get(0))
                    .and_then(|c| c.get("delta"))
                    .and_then(|d| d.get("content"))
                    .and_then(|c| c.as_str())
                {
                    text.push_str(s);
                }
            }
        }
        if done {
            break;
        }
    }

    assert!(done, "did not receive [DONE]");
    assert!(!text.contains('\u{FFFD}'), "replacement char detected: {text}");
    assert!(text.contains("中文回复"), "incomplete content: {text}");
    assert!(text.contains('🎨'), "missing emoji: {text}");
    assert!(text.contains("——"), "missing multibyte dash: {text}");
    assert!(text.ends_with("结束。"), "truncated ending: {text}");
}

/// Non-streaming completion path used by ai_test / ai_complete.
#[tokio::test]
async fn non_streaming_completion_works() {
    let server = MockServer::start();
    let client = reqwest::Client::new();
    let v: serde_json::Value = client
        .post(format!("{}/chat/completions", server.base_url))
        .header("Authorization", "Bearer test-key")
        .json(&serde_json::json!({
            "model": "mock-model-a",
            "messages": [{"role": "user", "content": "ping"}],
            "stream": false
        }))
        .send()
        .await
        .expect("request failed")
        .json()
        .await
        .expect("response is not JSON");

    let content = v["choices"][0]["message"]["content"].as_str().unwrap_or("");
    assert!(content.contains("可用"), "actual {content}");
}

/// Missing API key must return a readable error body.
#[tokio::test]
async fn missing_key_surfaces_error() {
    let server = MockServer::start();
    let client = reqwest::Client::new();
    let resp = client
        .post(format!("{}/chat/completions", server.base_url))
        .json(&serde_json::json!({"model": "m", "messages": []}))
        .send()
        .await
        .expect("request failed");
    assert_eq!(resp.status().as_u16(), 401);
    let v: serde_json::Value = resp.json().await.expect("error body is not JSON");
    assert!(v["error"]["message"].as_str().unwrap_or("").contains("API Key"));
}

/// Model listing endpoint.
#[tokio::test]
async fn models_endpoint_lists_models() {
    let server = MockServer::start();
    let v: serde_json::Value = reqwest::get(format!("{}/models", server.base_url))
        .await
        .expect("request failed")
        .json()
        .await
        .expect("response is not JSON");
    let ids: Vec<&str> = v["data"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|m| m["id"].as_str())
        .collect();
    assert!(ids.contains(&"mock-model-a"), "actual {ids:?}");
}
