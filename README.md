[![Docker](https://github.com/refractive-space/team-player/actions/workflows/docker-publish.yml/badge.svg?branch=main)](https://github.com/refractive-space/team-player/actions/workflows/docker-publish.yml)

# team-player

Alertmanager webhook transformer that converts Prometheus alerts to Microsoft Teams Adaptive Cards.

## Features

- Receives Alertmanager webhook payloads
- Transforms alerts into Adaptive Card format for Microsoft Teams
- Color-coded alerts (Attention for firing, Good for resolved)
- Shows firing and resolved alert counts with emoji indicators
- Expandable sections for labels and annotations
- Action buttons for silencing alerts and viewing in Prometheus
- Structured JSON logging with tracing
- Health check endpoint

## Building

```bash
cargo build --release
```

## Running Locally

```bash
export TEAMS_WEBHOOK_URL="https://your-power-automate-webhook-url"
cargo run
```

## Docker Build

```bash
docker build -t team-player:latest .
```

## Environment Variables

- `BIND_ADDR` - Server bind address (default: `0.0.0.0:8080`)
- `TEAMS_WEBHOOK_URL` - Microsoft Teams Power Automate webhook URL (required)
- `RUST_LOG` - Logging level (default: `team_player=debug,actix_web=info`)

## API Endpoints

- `GET /health` - Health check endpoint
- `POST /webhook` - Alertmanager webhook receiver

## Kubernetes Deployment

### Helm Chart

Install using Helm:

```bash
# Add the repository (if published to a Helm repo)
helm repo add refractive-space https://refractive-space.github.io/helm-charts
helm repo update

# Install the chart
helm install team-player refractive-space/team-player \
  --set teams.webhookUrl="https://your-power-automate-webhook-url"
```

Or install from the local chart:

```bash
# Install from local chart
helm install team-player ./helm/team-player \
  --set teams.webhookUrl="https://your-power-automate-webhook-url"

# Or use an existing secret
kubectl create secret generic team-player-webhook \
  --from-literal=webhookUrl="https://your-power-automate-webhook-url"

helm install team-player ./helm/team-player \
  --set teams.existingSecret="team-player-webhook"
```

### Helm Chart Configuration

Key configuration options in `values.yaml`:

```yaml
# Teams webhook configuration
teams:
  webhookUrl: ""  # Set via --set or use existingSecret
  existingSecret: ""  # Name of existing secret containing webhookUrl
  existingSecretKey: "webhookUrl"

# Resource limits
resources:
  limits:
    cpu: 200m
    memory: 128Mi
  requests:
    cpu: 100m
    memory: 64Mi

# Ingress configuration
ingress:
  enabled: false
  className: "nginx"
  hosts:
    - host: team-player.example.com
      paths:
        - path: /
          pathType: Prefix

# Autoscaling
autoscaling:
  enabled: false
  minReplicas: 1
  maxReplicas: 5
```

See [helm/team-player/values.yaml](helm/team-player/values.yaml) for all configuration options.

### Manual Kubernetes Manifests

See `kubernetes/apps/monitoring/team-player/` for raw Kubernetes manifests.

## Alertmanager Configuration

Configure Alertmanager to send alerts to team-player:

```yaml
receivers:
- name: 'team-player'
  webhook_configs:
  - url: 'http://team-player.monitoring.svc.cluster.local:8080/webhook'
    send_resolved: true

route:
  receiver: 'team-player'
  group_by: ['alertname', 'cluster', 'service']
  group_wait: 10s
  group_interval: 10s
  repeat_interval: 12h
```

## Testing

Send a test Alertmanager webhook:

```bash
curl -X POST http://localhost:8080/webhook \
  -H "Content-Type: application/json" \
  -d @test-alert.json
```

## References

- [go-teams-notify](https://github.com/atc0005/go-teams-notify)
- [prometheus-msteams](https://github.com/prometheus-msteams/prometheus-msteams)
- [Adaptive Cards Schema](https://adaptivecards.io/schemas/adaptive-card.json)
