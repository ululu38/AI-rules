# ModulaIOT Platform

IoT platform with **time-trigger dashboard**, chainable RS485 devices, real-time WebSocket telemetry.

## Architecture

```
Vue 3 Frontend (reactive)
    │  WebSocket + REST
    ▼
Rust Backend (axum · clean architecture)
    │  MQTT pub/sub
    ▼
Eclipse Mosquitto (MQTT broker)
    │
    ▼
ESP32 Hub  ── RS485 ──► Switch ──► Solenoid ──► …
         Node-RED (dev mock)
```

## Project Structure

```
iot/
├── docker-compose.yml          # All infra services
├── infra/
│   ├── mosquitto/config/       # MQTT broker config + ACL + passwd
│   ├── postgres/init.sql       # DB schema
│   └── nodered/flows.json      # Mock device flow
├── backend/                    # Rust backend (clean architecture)
│   ├── Cargo.toml
│   ├── Dockerfile
│   └── src/
│       ├── domain/             # Entities, value objects, errors
│       ├── application/        # Use-cases (device_service, auth, scheduler)
│       ├── infrastructure/     # DB, MQTT, Redis, WebSocket broadcaster
│       └── presentation/       # Axum router, handlers, WS handler
└── frontend/                   # Vue 3 + Vite + Pinia
    └── src/
        ├── views/              # Dashboard, Devices, Triggers, Login
        ├── components/         # DeviceTree (recursive)
        ├── stores/             # device.js, toast.js (Pinia)
        └── api.js              # Axios with auth interceptor
```

## What's Done

| Area | Status | Notes |
|---|---|---|
| Docker Compose | ✅ | Mosquitto + PostgreSQL + Redis + Node-RED + Backend + Frontend |
| PostgreSQL Schema | ✅ | users, devices, telemetry, triggers, device_sessions, topic_counter |
| MQTT Auth | ✅ | password file + ACL (backend full access, devices scoped) |
| Node-RED Mock | ✅ | Publishes fake telemetry to `/server` every 5 s |
| Rust Domain | ✅ | DeviceId (hex→bin→type_id), DeviceType, counter_to_topic (base62+ศ) |
| Auth Service | ✅ | Static HMAC token (permanent, per device) + short JWT (24 h) + user JWT (7 d) |
| Device Service | ✅ | register, request_token, search_device, push_message, get_device_tree |
| Trigger Scheduler | ✅ | Polls every 30 s, fires cron-due triggers via MQTT |
| MQTT Client | ✅ | rumqttc, subscribes `/server`, persists telemetry to DB, forwards to WS |
| REST API | ✅ | /auth/register, /auth/login, /device/*, /trigger, /telemetry/:hex |
| WebSocket | ✅ | `/ws` broadcasts all MQTT events to connected browser clients |
| Frontend Dashboard | ✅ | Stats, device tree, live MQTT feed, quick-push panel |
| Devices Page | ✅ | Register form (shows static token), tree with push buttons |
| Triggers Page | ✅ | Create + list cron triggers |

## Devices

| Type | type_id (hex) | Description |
|---|---|---|
| Hub | `01` | Internet gateway, one per chain |
| Switch | `02` | RS485 port expander (2–3 way) |
| Solenoid | `03` | Open/close water valve |

**device_id format:** 8 hex digits (32-bit). Upper byte = type_id.  
Example: `01244ACB` → Hub, raw = `0x01244ACB`

## MQTT Topics

| Direction | Topic | Usage |
|---|---|---|
| Server → Device | `/d/<base62_8>` | Primary command topic (assigned via `request_token`) |
| Server → Device | `/device/<hex>` | Fallback/Bootstrap command topic |
| Device → Server | `/server` | Telemetry & responses |

## Authentication Flow

```
1. Device registered  →  static_token = HMAC(device_id + JWT_SECRET)
                          stored on firmware, never expires

2. Device boots       →  POST /device/request_token
                          { device_id, token: static_token }
                          ← { topic }

3. Device uses        →  MQTT with static_token (if needed for broker)
                          Subscribes/publishes ONLY to the assigned dynamic topic
                          Server maps sessions in Redis for ACL verification
```

## How to Run

### Prerequisites
- Docker Desktop (or Docker Engine + Compose v2)

### 1. Configuration (.env)

Everything is configured via environment variables.

- Root `.env`: Shared secrets for `docker-compose`.
- `backend/.env`: Local Rust development settings.
- `frontend/.env`: Vite environment variables.

### 2. Generate MQTT passwords

The password generator now reads from the root `.env`:

```powershell
# Windows
python gen_passwd.py
```

### 3. Start all services

```powershell
cd iot
docker compose up -d
```

### 3. Access

| Service | URL |
|---|---|
| Frontend (Vue) | http://localhost:5173 |
| Backend API | http://localhost:8080/api |
| WebSocket | ws://localhost:8080/ws |
| Node-RED | http://localhost:1880 |
| MQTT | localhost:1883 |
| PostgreSQL | localhost:5432 (iot_user / iot_pass / iotdb) |
| Redis | localhost:6379 (password: redis_pass) |

### 4. Run backend locally (dev)

```powershell
cd backend
$env:DATABASE_URL = "postgres://iot_user:iot_pass@localhost:5432/iotdb"
$env:REDIS_URL    = "redis://:redis_pass@localhost:6379"
$env:MQTT_HOST    = "localhost"
$env:MQTT_USER    = "backend"
$env:MQTT_PASS    = "backend_pass"
$env:JWT_SECRET   = "dev_secret"
$env:RUST_LOG     = "info"
cargo run
```

### 5. Run frontend locally (dev)

```powershell
cd frontend
npm install
npm run dev
```

## API Reference (quick)

```
POST /api/auth/register          { username, email, password }
POST /api/auth/login             { email, password }

POST /api/device/register        { device_id, name?, parent_id? }    Bearer token
POST /api/device/request_token   { device_id, token }                 (static token)
POST /api/device/search          { device_id, token }                 Bearer token
POST /api/device/push            { device_id, token, payload }        Bearer token
GET  /api/device/tree                                                  Bearer token

POST /api/trigger                { device_id, cron_expr, action }     Bearer token
GET  /api/trigger                                                      Bearer token

GET  /api/telemetry/:device_hex                                        Bearer token
GET  /ws                         WebSocket upgrade
```

## Payload Examples

**search_device** (server → device):
```json
{
  "method": "search_device",
  "body": [{ "id": "1244ACBD", "children": [{ "id": "1244ACB8", "children": [] }] }]
}
```

**push_message** (server → device):
```json
{
  "method": "push_message",
  "body": [{ "id": "1244ACBD", "json": { "valve": "open" } }]
}
```

## TODO / Next Steps

- [ ] ESP32 firmware (PlatformIO) implementing RS485 discovery & MQTT auth
- [ ] Mosquitto dynamic ACL plugin (per-device topic lock after `request_token`)
- [ ] Telemetry chart on Dashboard (recharts / Chart.js)
- [ ] OTA firmware update support via MQTT
- [ ] Multi-tenant device sharing
