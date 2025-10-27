mod models;
mod templates;
mod webhook;

use actix_web::{middleware, web, App, HttpServer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Initialize structured logging
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "team_player=debug,actix_web=info".into()),
        )
        .with(tracing_subscriber::fmt::layer().json())
        .init();

    let bind_addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:8080".to_string());
    let teams_webhook_url = std::env::var("TEAMS_WEBHOOK_URL")
        .expect("TEAMS_WEBHOOK_URL environment variable must be set");

    tracing::info!(
        bind_addr = %bind_addr,
        "Starting team-player webhook transformer"
    );

    HttpServer::new(move || {
        App::new()
            .wrap(middleware::Logger::default())
            .app_data(web::Data::new(teams_webhook_url.clone()))
            .route("/health", web::get().to(webhook::health))
            .route("/webhook", web::post().to(webhook::handle_alertmanager))
    })
    .bind(&bind_addr)?
    .run()
    .await
}
