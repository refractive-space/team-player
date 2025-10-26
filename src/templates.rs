use crate::models::*;

/// Build an Adaptive Card payload from an Alertmanager webhook
pub fn build_adaptive_card(webhook: &AlertmanagerWebhook) -> AdaptiveCardPayload {
    let firing_count = webhook.firing_alerts().len();
    let resolved_count = webhook.resolved_alerts().len();

    // Build the title with emoji indicators
    let mut title_parts = Vec::new();
    if firing_count > 0 {
        title_parts.push(format!("FIRING: {}] 🔥", firing_count));
    }
    if resolved_count > 0 {
        title_parts.push(format!("RESOLVED: {}] ✅", resolved_count));
    }

    let alertname = webhook.alertname().unwrap_or("Alert");
    let title = if title_parts.is_empty() {
        alertname.to_string()
    } else {
        format!("[{} {}", title_parts.join(" ["), alertname)
    };

    // Determine color based on status
    let color = if firing_count > 0 {
        "Attention"
    } else if resolved_count > 0 {
        "Good"
    } else {
        "Default"
    };

    // Build the card body
    let mut body_items = vec![
        // Title
        CardElement::TextBlock(TextBlock {
            id: Some("alert-summary-title".to_string()),
            text: title,
            wrap: None,
            weight: Some("Bolder".to_string()),
            size: Some("ExtraLarge".to_string()),
            color: Some(color.to_string()),
            horizontal_alignment: Some("Left".to_string()),
            spacing: None,
        }),
    ];

    // Summary container
    let mut summary_items = vec![
        CardElement::TextBlock(TextBlock {
            id: Some("alert-summary-description".to_string()),
            text: format!("{} alerts are firing", firing_count),
            wrap: Some(true),
            weight: None,
            size: None,
            color: None,
            horizontal_alignment: None,
            spacing: None,
        }),
    ];

    // Add action buttons (Silence and View in Prometheus)
    let mut actions = vec![];

    // Build silence URL
    let silence_filter = build_silence_url(&webhook.common_labels, &webhook.external_url);
    actions.push(Action::OpenUrl {
        id: Some("silence".to_string()),
        title: "Silence".to_string(),
        url: silence_filter,
    });

    // Add View in Prometheus button if we have a generator URL from first alert
    if let Some(first_alert) = webhook.alerts.first() {
        if !first_alert.generator_url.is_empty() {
            actions.push(Action::OpenUrl {
                id: Some("prom".to_string()),
                title: "View in Prometheus".to_string(),
                url: first_alert.generator_url.clone(),
            });
        }
    }

    summary_items.push(CardElement::ActionSet(ActionSet {
        id: Some("alert-silence-action".to_string()),
        actions,
    }));

    body_items.push(CardElement::Container(Container {
        id: Some("alert-summary-container".to_string()),
        padding: Some("None".to_string()),
        separator: None,
        style: None,
        is_visible: None,
        items: summary_items,
    }));

    // Add firing alerts
    for (index, alert) in webhook.firing_alerts().iter().enumerate() {
        body_items.push(build_alert_container(alert, index, "firing"));
    }

    // Add resolved alerts
    for (index, alert) in webhook.resolved_alerts().iter().enumerate() {
        body_items.push(build_alert_container(alert, index, "resolved"));
    }

    // Wrap everything in the main container
    let main_container = CardElement::Container(Container {
        id: Some("alert-msg".to_string()),
        padding: Some("Default".to_string()),
        separator: None,
        style: None,
        is_visible: None,
        items: body_items,
    });

    AdaptiveCardPayload {
        card_type: "message".to_string(),
        attachments: vec![Attachment {
            content_type: "application/vnd.microsoft.card.adaptive".to_string(),
            content: AdaptiveCard {
                schema: "http://adaptivecards.io/schemas/adaptive-card.json".to_string(),
                card_type: "AdaptiveCard".to_string(),
                version: "1.2".to_string(),
                padding: Some("None".to_string()),
                msteams: Some(MsTeamsProperties {
                    width: "Full".to_string(),
                }),
                body: vec![main_container],
            },
        }],
    }
}

/// Build an alert container with labels and annotations
fn build_alert_container(alert: &Alert, index: usize, _alert_type: &str) -> CardElement {
    let alertname = alert.labels.get("alertname").map(|s| s.as_str()).unwrap_or("Unknown");
    let description = alert.annotations.get("description").map(|s| s.as_str()).unwrap_or("");

    let mut items = vec![
        CardElement::TextBlock(TextBlock {
            id: Some(format!("alert-{}-summary", index)),
            text: alertname.to_string(),
            wrap: Some(true),
            weight: Some("Bolder".to_string()),
            size: Some("Medium".to_string()),
            color: None,
            horizontal_alignment: None,
            spacing: None,
        }),
        CardElement::TextBlock(TextBlock {
            id: Some(format!("alert-{}-description", index)),
            text: description.to_string(),
            wrap: Some(true),
            weight: Some("Lighter".to_string()),
            size: Some("Small".to_string()),
            color: None,
            horizontal_alignment: None,
            spacing: None,
        }),
    ];

    // Add expandable View Labels and View Annotations cards
    let labels_text = format!("{:#?}", alert.labels);
    let annotations_text = format!("{:#?}", alert.annotations);

    let actions = vec![
        Action::ShowCard {
            title: "View Labels".to_string(),
            card: ShowCardContent {
                card_type: "AdaptiveCard".to_string(),
                body: vec![CardElement::TextBlock(TextBlock {
                    id: None,
                    text: labels_text,
                    wrap: Some(true),
                    weight: None,
                    size: None,
                    color: None,
                    horizontal_alignment: None,
                    spacing: None,
                })],
            },
        },
        Action::ShowCard {
            title: "View Annotations".to_string(),
            card: ShowCardContent {
                card_type: "AdaptiveCard".to_string(),
                body: vec![CardElement::TextBlock(TextBlock {
                    id: None,
                    text: annotations_text,
                    wrap: Some(true),
                    weight: None,
                    size: None,
                    color: None,
                    horizontal_alignment: None,
                    spacing: None,
                })],
            },
        },
    ];

    items.push(CardElement::ActionSet(ActionSet {
        id: Some(format!("alert-{}-actions", index)),
        actions,
    }));

    CardElement::Container(Container {
        id: Some(format!("{}-alerts-container", index)),
        padding: Some("None".to_string()),
        separator: Some(true),
        style: None,
        is_visible: Some(true),
        items: vec![CardElement::Container(Container {
            id: Some(format!("alert-{}-msg-container", index)),
            padding: Some("None".to_string()),
            separator: Some(true),
            style: None,
            is_visible: None,
            items,
        })],
    })
}

/// Build a URL for silencing alerts in Alertmanager
/// Based on: https://github.com/prometheus-msteams/prometheus-msteams
fn build_silence_url(labels: &std::collections::HashMap<String, String>, external_url: &str) -> String {
    let mut filter_parts = Vec::new();

    // Add alertname first if it exists
    if let Some(alertname) = labels.get("alertname") {
        filter_parts.push(format!("alertname%3D%22{}%22", urlencoding::encode(alertname)));
    }

    // Add other labels
    for (key, value) in labels.iter() {
        if key != "alertname" {
            filter_parts.push(format!("%2C{}%3D%22{}%22",
                urlencoding::encode(key),
                urlencoding::encode(value)));
        }
    }

    let filter = filter_parts.join("");
    format!("{}/#/silences/new?filter=%7B{}%7D", external_url, filter)
}
