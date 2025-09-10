use actix_web::{web, App, HttpRequest, HttpResponse, HttpServer, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::Duration;
use tokio::time;

#[derive(Serialize, Deserialize)]
struct RequestInfo {
    headers: HashMap<String, String>,
    body: String,
}

// HTTP 服务器处理函数
async fn echo_request(req: HttpRequest, body: web::Bytes) -> Result<HttpResponse> {
    // 获取所有请求头
    let mut headers = HashMap::new();
    for (name, value) in req.headers() {
        headers.insert(
            name.to_string(),
            value.to_str().unwrap_or("<invalid>").to_string(),
        );
    }

    // 获取请求体
    let body_str = String::from_utf8_lossy(&body).to_string();

    let request_info = RequestInfo {
        headers,
        body: body_str,
    };

    Ok(HttpResponse::Ok().json(request_info))
}

// HTTP 客户端函数 - 使用 reqwest 实现长连接
async fn http_client() {
    // 创建 reqwest 客户端，使用默认的连接池配置
    // reqwest 默认启用 keep-alive 和连接池
    let client = reqwest::Client::builder()
        .pool_idle_timeout(Duration::from_secs(90))  // 增加空闲超时时间
        .pool_max_idle_per_host(10)  // 允许更多空闲连接
        .tcp_keepalive(Duration::from_secs(60))
        .build()
        .unwrap();
    
    let mut interval = time::interval(Duration::from_secs(1));

    loop {
        interval.tick().await;
        
        // 发送 POST 请求，使用 JSON 方法让 reqwest 自动管理连接
        let response = client
            .post("http://127.0.0.1:8080/echo")
            .header("User-Agent", "reqwest-keep-alive-client")
            .json(&serde_json::json!({
                "message": "Hello from client",
                "timestamp": "2024-01-01T00:00:00Z"
            }))
            .send()
            .await;

        match response {
            Ok(resp) => {
                println!("✅ 客户端请求成功，状态码: {}", resp.status());
                if let Ok(text) = resp.text().await {
                    println!("📥 服务器响应: {}", text);
                }
            }
            Err(e) => {
                println!("❌ 客户端请求失败: {}", e);
            }
        }
        println!("---");
    }
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    println!("🚀 启动 HTTP 服务器和客户端...");

    // 启动 HTTP 客户端任务
    tokio::spawn(async {
        // 等待服务器启动
        tokio::time::sleep(Duration::from_secs(2)).await;
        http_client().await;
    });

    // 启动 HTTP 服务器
    println!("🌐 HTTP 服务器启动在 http://127.0.0.1:8080");
    println!("📡 接口: POST /echo - 返回请求的 header 和 body");
    
    HttpServer::new(|| {
        App::new()
            .route("/echo", web::post().to(echo_request))
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}
