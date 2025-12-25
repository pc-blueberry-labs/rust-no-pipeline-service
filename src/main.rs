use actix_web::{get, web, App, HttpResponse, HttpServer, Responder};
use serde::Serialize;
use std::env;

#[derive(Serialize)]
struct MessageResponse {
    message: String,
}

#[derive(Serialize)]
struct HealthResponse {
    status: String,
}

#[get("/")]
async fn index() -> impl Responder {
    HttpResponse::Ok().json(MessageResponse {
        message: "Hello from rust-no-pipeline-service!".to_string(),
    })
}

#[get("/health")]
async fn health() -> impl Responder {
    HttpResponse::Ok().json(HealthResponse {
        status: "healthy".to_string(),
    })
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let port = env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let bind_address = format!("0.0.0.0:{}", port);
    
    println!("Server starting on {}", bind_address);
    
    HttpServer::new(|| {
        App::new()
            .service(index)
            .service(health)
    })
    .bind(&bind_address)?
    .run()
    .await
}
