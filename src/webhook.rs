use crate::models::AlertmanagerWebhook;
use crate::templates::build_adaptive_card;
use actix_web::{web, HttpResponse, Result};
use tracing::{error, info, instrument};

/// Health check endpoint
pub async fn health() -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "status": "healthy",
        "service": "team-player"
    })))
}

/// Handle incoming Alertmanager webhook and forward to Teams
#[instrument(skip(webhook, teams_url), fields(
    receiver = %webhook.receiver,
    status = %webhook.status,
    alert_count = webhook.alerts.len(),
    firing_count = webhook.firing_alerts().len(),
    resolved_count = webhook.resolved_alerts().len()
))]
pub async fn handle_alertmanager(
    webhook: web::Json<AlertmanagerWebhook>,
    teams_url: web::Data<String>,
) -> Result<HttpResponse> {
    info!(
        receiver = %webhook.receiver,
        status = %webhook.status,
        alerts = webhook.alerts.len(),
        firing = webhook.firing_alerts().len(),
        resolved = webhook.resolved_alerts().len(),
        "Received Alertmanager webhook"
    );

    // Build the Adaptive Card
    let card = build_adaptive_card(&webhook);

    // Serialize to JSON for logging
    let card_json = serde_json::to_string_pretty(&card)
        .unwrap_or_else(|_| "failed to serialize card".to_string());

    info!(
        card_type = "AdaptiveCard",
        "Built Adaptive Card payload: {}",
        &card_json[..card_json.len().min(500)] // Log first 500 chars
    );

    // Send to Teams webhook
    let client = reqwest::Client::new();
    match client
        .post(teams_url.as_ref())
        .json(&card)
        .send()
        .await
    {
        Ok(response) => {
            let status = response.status();
            let response_body = response
                .text()
                .await
                .unwrap_or_else(|_| "failed to read response".to_string());

            if status.is_success() {
                info!(
                    status = %status,
                    response = %response_body,
                    "Successfully sent card to Teams"
                );
                Ok(HttpResponse::Ok().json(serde_json::json!({
                    "status": "success",
                    "teams_status": status.as_u16(),
                    "message": "Alert sent to Teams successfully"
                })))
            } else {
                error!(
                    status = %status,
                    response = %response_body,
                    "Teams webhook returned error"
                );
                Ok(HttpResponse::BadGateway().json(serde_json::json!({
                    "status": "error",
                    "teams_status": status.as_u16(),
                    "message": response_body
                })))
            }
        }
        Err(e) => {
            error!(
                error = %e,
                "Failed to send request to Teams webhook"
            );
            Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "status": "error",
                "message": format!("Failed to send to Teams: {}", e)
            })))
        }
    }
}
