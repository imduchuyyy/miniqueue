use axum::{routing::get, Router, serve};
use tokio::net::TcpListener;
use std::env;

async fn handle_hello() -> &'static str {
    println!("call hello world");
    "Hello, world!"
}

#[tokio::main]
async fn main() {
    let port = env::var("PORT").unwrap_or_else(|_| "3000".to_string());
    let addr = format!("127.0.0.1:{}", port);

    let app = Router::new()
        .route("/hello", get(handle_hello));

    let listener = TcpListener::bind(&addr).await.unwrap();

    println!("Listening on http://{}", addr);

    serve(listener, app).await.unwrap();
}

