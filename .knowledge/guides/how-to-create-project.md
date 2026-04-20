# 📘 KB-001: How to Create Project Rules

## 🎯 OBJECTIVE

คู่มือนี้สอน AI ในการสร้างไฟล์ `.project-rules.md` ใหม่ให้ถูกต้องตามมาตรฐาน

---

## 🤖 AI PROCEDURE (ขั้นตอนสำหรับ AI)

### Step 1: ดึง `.cursorrules` มาตรฐานจาก GitHub

เพื่อยืนยันว่ารู้จัก Company Policy ก่อนสร้างกฎโปรเจกต์:

```powershell
Invoke-WebRequest -Uri "https://raw.githubusercontent.com/ululu37/AI-rules/main/.cursorrules" -OutFile ".cursorrules"
```

### Step 2: สอบถาม Boss เกี่ยวกับโปรเจกต์ใหม่

AI ต้องถามข้อมูลดังนี้ก่อนเขียนไฟล์:

```
📋 REQUIRED INFORMATION:
1. ชื่อโปรเจกต์: (เช่น "ModulaIOT", "SmartFactory")
2. จุดมุ่งหมายของโปรเจกต์ใน 1 บรรทัด:
3. Authentication Architecture (ละเอียด):
   - ระบบที่ใช้: (เช่น JWT, OAuth2, API Key)
   - JSON Specification สำหรับ Login/Auth:
   - วิธีการแชร์ Auth ระหว่าง Service: (เช่น Shared Secret, Auth Service, Redis Session)
4. Business Logic & Protocol (ละเอียด):
   - JSON format สำหรับการรับส่งข้อมูล (เช่น Header/Payload structure)
   - มาตรฐานการสร้าง ID/UUID: (เช่น UUID v4, v7 หรือ 8-digit random)
   - Static System IDs: (เช่น รายการ device_type_id, service_id)
   - Communication Protocol: (เช่น MQTT, HTTP, gRPC)
   - Data Flow: (เช่น Device → MQTT → Backend → PostgreSQL)

🔧 OPTIONAL:
   - MQTT Schema/Topic Format ถ้ามี:
   - Services ที่มีในโปรเจกต์: (เช่น backend, frontend, infra, iot-device)
   - Constraints พิเศษ: (เช่น "Hub ID ต้องเป็น 8 หลักเสมอ")
```

### Step 3: สร้างไฟล์ตามเทมเพลต

AI ต้องเขียนไฟล์ `.project-rules.md` ใหม่โดยใช้เทมเพลตด้านล่างและเติมข้อมูลจาก Boss

---

## 📄 TEMPLATE STANDARD

````markdown
# 🔵 PROJECT RULES: [PROJECT_NAME]

## 📂 Project Focus: [คำอธิบายสั้นๆ ใน 1 บรรทัด]

[ขยายความการทำงานของโปรเจกต์ 2-3 บรรทัด]

---

## 🔐 AUTHENTICATION & SECURITY ARCHITECTURE (UNIFIED)

AI ต้องระบุรายละเอียด Auth ให้ชัดเจนเพื่อให้ทุก Service ใช้ระบบเดียวกัน:

- **Method**: [เช่น JWT with RSA256]
- **Shared Auth Logic**: [อธิบายว่า Service ใหม่จะใช้ระบบ Auth เดิมได้อย่างไร เช่น "Validate token via Auth Service at :8080/verify"]
- **JSON API SPECIFICATION (AUTH)**:
  ```json
  {
    "auth_endpoint": "/api/v1/auth/login",
    "method": "POST",
    "request": {
      "username": "string",
      "password": "string"
    },
    "response_success": {
      "access_token": "string",
      "expires_in": 3600
    }
  }
  ```
````

---

## 🏗️ BUSINESS LOGIC & ARCHITECTURE (PROTOCOL & IDENTIFIERS)

รายละเอียดการสื่อสารและมาตรฐานข้อมูล:

- **JSON Message Format**: [ระบุโครงสร้าง JSON มาตรฐานที่โปรเจกต์ใช้]
  - Example Payload:
    ```json
    {
      "header": { "msg_id": "UUID", "ts": 123456789, "type": "DATA" },
      "payload": { "device_id": "...", "data": {} }
    }
    ```
- **Identifier Standards**: [ระบุวิธีเจน UUID เช่น "ใช้ UUID v4 สำหรับทุก ID"]
- **System Static Constants**:
  - `device_type_id`: [ระบุ ID คงที่ เช่น 01=Hub, 02=Sensor]
  - `project_prefix`: [เช่น "IOT_"]
- **[Protocol & Schema]**:
  - [Direction 1]: `[topic/endpoint format]`
  - [Direction 2]: `[topic/endpoint format]`
- **Data Persistence**: [ระบุว่าข้อมูลไปเก็บที่ไหน เช่น PostgreSQL, Redis]
- **[ฟีเจอร์สำคัญอื่นๆ]**: [อธิบาย]

---

## 🧭 ROUTING TO NEXT LAYERS

1. **Check Local Context**: AI must read **`.local-dev-rules.md`** to see the dev's current local state.
2. **Check Service Context**: AI must read **`.service-rules.md`** inside the relevant directory:
   - `[service-1]/` -> Go to `[service-1]/.service-rules.md`
   - `[service-2]/` -> Go to `[service-2]/.service-rules.md`
   - [เพิ่ม Service ตามที่โปรเจกต์มี]

---

## 🛠️ PROJECT TOOLS

- **Docker**: All services must be orchestrated via `docker-compose.yml`.
- **Scripts**: Always check `/scripts` folder for automation utilities.
- **[เครื่องมืออื่นๆ ที่โปรเจกต์ใช้]**: [อธิบาย]

---

_Status: Active Development_

```

---

## ✅ CHECKLIST ก่อนบันทึกไฟล์

- [ ] มีบรรทัดแรก "Project Focus" อธิบายจุดมุ่งหมายครบถ้วน
- [ ] มีส่วน `BUSINESS LOGIC` ระบุ Authentication และ Protocol หลัก
- [ ] มีส่วน `ROUTING` ชี้ไปยัง Service ทุกตัวที่มีในโปรเจกต์
- [ ] **ห้าม** ซ้ำกฎที่มีอยู่ใน `.cursorrules` แล้ว (Inherit เท่านั้น)
- [ ] **ห้าม** Hardcode secrets, IPs, หรือ URLs ของ Environment

---
_Authorized by: AI Governance Board_
```
