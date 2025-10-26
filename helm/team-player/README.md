# team-player Helm Chart

Helm chart for deploying team-player, an Alertmanager webhook transformer for Microsoft Teams.

## Installation

### From local chart

```bash
helm install team-player ./helm/team-player \
  --set teams.webhookUrl="https://your-power-automate-webhook-url"
```

### Using existing secret

```bash
# Create secret with webhook URL
kubectl create secret generic team-player-webhook \
  --from-literal=webhookUrl="https://your-power-automate-webhook-url"

# Install chart
helm install team-player ./helm/team-player \
  --set teams.existingSecret="team-player-webhook"
```

### With custom values

```bash
helm install team-player ./helm/team-player \
  --values custom-values.yaml
```

## Configuration

### Required Configuration

| Parameter | Description | Default |
|-----------|-------------|---------|
| `teams.webhookUrl` | Microsoft Teams webhook URL (required if not using existingSecret) | `""` |
| `teams.existingSecret` | Name of existing secret containing webhook URL | `""` |

### Common Configuration

| Parameter | Description | Default |
|-----------|-------------|---------|
| `replicaCount` | Number of replicas | `1` |
| `image.registry` | Image registry | `docker.io` |
| `image.repository` | Image repository | `refractivespace/team-player` |
| `image.tag` | Image tag (defaults to chart appVersion) | `""` |
| `image.pullPolicy` | Image pull policy | `IfNotPresent` |
| `service.type` | Kubernetes service type | `ClusterIP` |
| `service.port` | Service port | `8080` |
| `resources.limits.cpu` | CPU limit | `200m` |
| `resources.limits.memory` | Memory limit | `128Mi` |
| `resources.requests.cpu` | CPU request | `100m` |
| `resources.requests.memory` | Memory request | `64Mi` |

### Ingress Configuration

| Parameter | Description | Default |
|-----------|-------------|---------|
| `ingress.enabled` | Enable ingress | `false` |
| `ingress.className` | Ingress class name | `""` |
| `ingress.annotations` | Ingress annotations | `{}` |
| `ingress.hosts` | Ingress hosts configuration | See values.yaml |
| `ingress.tls` | Ingress TLS configuration | `[]` |

### Autoscaling Configuration

| Parameter | Description | Default |
|-----------|-------------|---------|
| `autoscaling.enabled` | Enable HPA | `false` |
| `autoscaling.minReplicas` | Minimum replicas | `1` |
| `autoscaling.maxReplicas` | Maximum replicas | `5` |
| `autoscaling.targetCPUUtilizationPercentage` | Target CPU utilization | `80` |

### Application Configuration

| Parameter | Description | Default |
|-----------|-------------|---------|
| `config.bindAddr` | Server bind address | `0.0.0.0:8080` |
| `config.logLevel` | Logging level | `team_player=info,actix_web=info` |

## Examples

### Basic Installation

```bash
helm install team-player ./helm/team-player \
  --set teams.webhookUrl="https://prod-xxx.webhook.office.com/webhookb2/xxx"
```

### With Ingress

```bash
helm install team-player ./helm/team-player \
  --set teams.webhookUrl="https://prod-xxx.webhook.office.com/webhookb2/xxx" \
  --set ingress.enabled=true \
  --set ingress.className=nginx \
  --set ingress.hosts[0].host=team-player.example.com \
  --set ingress.hosts[0].paths[0].path=/ \
  --set ingress.hosts[0].paths[0].pathType=Prefix
```

### With Autoscaling

```bash
helm install team-player ./helm/team-player \
  --set teams.webhookUrl="https://prod-xxx.webhook.office.com/webhookb2/xxx" \
  --set autoscaling.enabled=true \
  --set autoscaling.minReplicas=2 \
  --set autoscaling.maxReplicas=10
```

## Upgrading

```bash
helm upgrade team-player ./helm/team-player \
  --set teams.webhookUrl="https://your-power-automate-webhook-url"
```

## Uninstalling

```bash
helm uninstall team-player
```

## Alertmanager Configuration

After installing the chart, configure Alertmanager to send webhooks:

```yaml
receivers:
- name: 'team-player'
  webhook_configs:
  - url: 'http://team-player:8080/webhook'
    send_resolved: true

route:
  receiver: 'team-player'
```

## Troubleshooting

### Check pod status

```bash
kubectl get pods -l app.kubernetes.io/name=team-player
```

### View logs

```bash
kubectl logs -l app.kubernetes.io/name=team-player -f
```

### Test health endpoint

```bash
kubectl port-forward svc/team-player 8080:8080
curl http://localhost:8080/health
```

### Test webhook endpoint

```bash
kubectl port-forward svc/team-player 8080:8080
curl -X POST http://localhost:8080/webhook \
  -H "Content-Type: application/json" \
  -d '{"version":"4","groupKey":"test","status":"firing","receiver":"test","groupLabels":{},"commonLabels":{"alertname":"TestAlert"},"commonAnnotations":{},"externalURL":"http://alertmanager:9093","alerts":[{"status":"firing","labels":{"alertname":"TestAlert"},"annotations":{"description":"This is a test"},"startsAt":"2024-01-01T00:00:00Z","endsAt":"0001-01-01T00:00:00Z"}]}'
```
