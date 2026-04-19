"""
Generate a mosquitto 2.0 compatible passwd file.
Mosquitto 2.0 default: PBKDF2-HMAC-SHA512, 101 iterations, 12-byte salt.
Format: username:$7$<iterations>$<b64salt>$<b64hash>
"""

import os, hashlib, base64

ITERATIONS = 101

def make_entry(username: str, password: str) -> str:
    salt      = os.urandom(12)
    key       = hashlib.pbkdf2_hmac("sha512", password.encode(), salt, ITERATIONS)
    b64salt   = base64.b64encode(salt).decode()
    b64key    = base64.b64encode(key).decode()
    return f"{username}:$7${ITERATIONS}${b64salt}${b64key}"

# Load root .env
import pathlib
root_env = pathlib.Path(__file__).parent / ".env"
env_vars = {}
if root_env.exists():
    for line in root_env.read_text().splitlines():
        if "=" in line and not line.startswith("#"):
            k, v = line.split("=", 1)
            env_vars[k.strip()] = v.strip()

users = [
    (env_vars.get("MQTT_BACKEND_USER", "backend"), env_vars.get("MQTT_BACKEND_PASS", "backend_pass")),
    (env_vars.get("MQTT_NODERED_USER", "nodered"), env_vars.get("MQTT_NODERED_PASS", "nodered_pass")),
]

lines = [make_entry(u, p) for u, p in users]
out   = "\n".join(lines) + "\n"

import pathlib, sys
out_path = pathlib.Path(__file__).parent / "infra" / "mosquitto" / "config" / "passwd"
out_path.parent.mkdir(parents=True, exist_ok=True)
out_path.write_text(out)
print(f"Written to {out_path}")
for line in lines:
    print(" ", line[:60], "...")
