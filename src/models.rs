use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Alertmanager webhook payload
/// Based on: https://github.com/prometheus-msteams/prometheus-msteams/blob/master/pkg/models/models.go
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AlertmanagerWebhook {
    pub version: String,
    pub group_key: String,
    pub status: String,
    pub receiver: String,

    pub group_labels: HashMap<String, String>,
    pub common_labels: HashMap<String, String>,
    pub common_annotations: HashMap<String, String>,

    #[serde(rename = "externalURL")]
    pub external_url: String,
    pub alerts: Vec<Alert>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Alert {
    pub status: String,
    pub labels: HashMap<String, String>,
    pub annotations: HashMap<String, String>,
    pub starts_at: String,
    pub ends_at: String,
    #[serde(default, rename = "generatorURL")]
    pub generator_url: String,
    #[serde(default)]
    pub fingerprint: String,
}

impl AlertmanagerWebhook {
    /// Get alerts that are firing
    pub fn firing_alerts(&self) -> Vec<&Alert> {
        self.alerts
            .iter()
            .filter(|a| a.status == "firing")
            .collect()
    }

    /// Get alerts that are resolved
    pub fn resolved_alerts(&self) -> Vec<&Alert> {
        self.alerts
            .iter()
            .filter(|a| a.status == "resolved")
            .collect()
    }

    /// Get severity from common labels (critical, warning, info, etc.)
    #[allow(dead_code)]
    pub fn severity(&self) -> Option<&str> {
        self.common_labels.get("severity").map(|s| s.as_str())
    }

    /// Get alert name from common labels
    pub fn alertname(&self) -> Option<&str> {
        self.common_labels.get("alertname").map(|s| s.as_str())
    }
}

/// Adaptive Card payload for Microsoft Teams
/// Based on: https://github.com/atc0005/go-teams-notify
#[derive(Debug, Clone, Serialize)]
pub struct AdaptiveCardPayload {
    #[serde(rename = "type")]
    pub card_type: String,
    pub attachments: Vec<Attachment>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Attachment {
    #[serde(rename = "contentType")]
    pub content_type: String,
    pub content: AdaptiveCard,
}

#[derive(Debug, Clone, Serialize)]
pub struct AdaptiveCard {
    #[serde(rename = "$schema")]
    pub schema: String,
    #[serde(rename = "type")]
    pub card_type: String,
    pub version: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub padding: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub msteams: Option<MsTeamsProperties>,
    pub body: Vec<CardElement>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MsTeamsProperties {
    pub width: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type")]
#[allow(dead_code)]
pub enum CardElement {
    Container(Container),
    TextBlock(TextBlock),
    ActionSet(ActionSet),
    FactSet(FactSet),
}

#[derive(Debug, Clone, Serialize)]
pub struct Container {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub padding: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub separator: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<String>,
    #[serde(rename = "isVisible", skip_serializing_if = "Option::is_none")]
    pub is_visible: Option<bool>,
    pub items: Vec<CardElement>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TextBlock {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wrap: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weight: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(rename = "horizontalAlignment", skip_serializing_if = "Option::is_none")]
    pub horizontal_alignment: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spacing: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ActionSet {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub actions: Vec<Action>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type")]
pub enum Action {
    #[serde(rename = "Action.OpenUrl")]
    OpenUrl {
        #[serde(skip_serializing_if = "Option::is_none")]
        id: Option<String>,
        title: String,
        url: String,
    },
    #[serde(rename = "Action.ShowCard")]
    ShowCard {
        title: String,
        card: ShowCardContent,
    },
}

#[derive(Debug, Clone, Serialize)]
pub struct ShowCardContent {
    #[serde(rename = "type")]
    pub card_type: String,
    pub body: Vec<CardElement>,
}

#[derive(Debug, Clone, Serialize)]
pub struct FactSet {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub facts: Vec<Fact>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Fact {
    pub title: String,
    pub value: String,
}
