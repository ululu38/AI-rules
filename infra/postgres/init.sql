-- ──────────────────────────────────────────────────────────────
-- IoT Platform Database Schema
-- ──────────────────────────────────────────────────────────────

CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

-- ── Users ──────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS users (
    id          UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    username    TEXT UNIQUE NOT NULL,
    email       TEXT UNIQUE NOT NULL,
    password    TEXT NOT NULL,          -- bcrypt hash
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ── Devices ────────────────────────────────────────────────────
-- device_id: 8-digit hex (32-bit). Upper 8 bits = type_id.
-- device type: 0x01=hub, 0x02=switch, 0x03=solenoid
CREATE TABLE IF NOT EXISTS devices (
    id            UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    device_id_hex CHAR(8) NOT NULL UNIQUE,   -- e.g. "1244ACBD"
    device_id_bin BIGINT  NOT NULL UNIQUE,   -- parsed integer
    type_id       SMALLINT NOT NULL,          -- upper 8 bits
    user_id       UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    name          TEXT,
    parent_id     UUID REFERENCES devices(id),
    mqtt_topic    TEXT,                       -- assigned short topic (base62)
    static_token  TEXT NOT NULL,             -- HMAC(device_id_hex + secret)
    created_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_devices_user_id    ON devices(user_id);
CREATE INDEX IF NOT EXISTS idx_devices_type_id    ON devices(type_id);
CREATE INDEX IF NOT EXISTS idx_devices_parent_id  ON devices(parent_id);

-- ── Device telemetry ───────────────────────────────────────────
CREATE TABLE IF NOT EXISTS telemetry (
    id         BIGSERIAL PRIMARY KEY,
    device_id  UUID NOT NULL REFERENCES devices(id) ON DELETE CASCADE,
    payload    JSONB NOT NULL,
    received_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_telemetry_device_id    ON telemetry(device_id);
CREATE INDEX IF NOT EXISTS idx_telemetry_received_at  ON telemetry(received_at DESC);

-- ── Time Triggers ──────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS triggers (
    id          UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id     UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    device_id   UUID NOT NULL REFERENCES devices(id) ON DELETE CASCADE,
    cron_expr   TEXT NOT NULL,             -- e.g. "0 6 * * *"
    action      JSONB NOT NULL,            -- payload to push
    enabled     BOOLEAN NOT NULL DEFAULT TRUE,
    last_run    TIMESTAMPTZ,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ── MQTT topic counter (base62 + Thai ศ prefix when overflow) ──
CREATE TABLE IF NOT EXISTS topic_counter (
    id      INT PRIMARY KEY DEFAULT 1,
    current BIGINT NOT NULL DEFAULT 0,
    CHECK (id = 1)
);
INSERT INTO topic_counter VALUES (1, 0) ON CONFLICT DO NOTHING;

-- ── Short token sessions (per connection) ──────────────────────
CREATE TABLE IF NOT EXISTS device_sessions (
    id           UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    device_id    UUID NOT NULL REFERENCES devices(id) ON DELETE CASCADE,
    short_token  TEXT NOT NULL UNIQUE,
    expires_at   TIMESTAMPTZ NOT NULL,
    mqtt_topic   TEXT NOT NULL,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_sessions_device_id  ON device_sessions(device_id);
CREATE INDEX IF NOT EXISTS idx_sessions_short_token ON device_sessions(short_token);
