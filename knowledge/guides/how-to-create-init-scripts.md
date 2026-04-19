# 📘 KB-002: How to Create `init-rules.ps1`

## 🎯 OBJECTIVE
คู่มือนี้สอน AI ในการสร้างไฟล์ `init-rules.ps1` ใหม่ให้ถูกต้องตามมาตรฐาน ModulaIOT

---

## 🤖 AI PROCEDURE (ขั้นตอนสำหรับ AI)

### Step 1: ดึง `.cursorrules` มาตรฐานจาก GitHub
ก่อนสร้างสคริปต์ใหม่ ให้ AI ดาวน์โหลด `.cursorrules` ล่าสุดเพื่อยืนยัน BASE_URL และโครงสร้างที่ถูกต้อง:
```powershell
Invoke-WebRequest -Uri "https://raw.githubusercontent.com/ululu37/AI-rules/main/.cursorrules" -OutFile ".cursorrules"
```

### Step 2: สอบถาม Boss เกี่ยวกับ Service ใหม่
เมื่อ Boss ขอสร้างสคริปต์สำหรับ Service ใหม่ AI ต้องถามข้อมูลดังนี้:

```
📋 REQUIRED INFORMATION:
1. ชื่อ Service/Project: (เช่น "iot-device", "analytics")
2. GitHub URL ของ .cursorrules: (ค่าเริ่มต้น: AI-rules main branch)
3. GitHub URL ของ .project-rules.md: 
4. GitHub URL ของ .local-dev-rules.md:
5. GitHub URL ของ .service-rules.md สำหรับแต่ละ Service:
   - [service-name]: <url>
   
🔧 OPTIONAL (Comment ไว้ในไฟล์):
- Protocol ที่ใช้: (เช่น MQTT, HTTP, gRPC)
- Service Format: (เช่น IoT Device → MQTT topic format)
- Platform Dependencies: (เช่น ThingsBoard, EMQX)
- Temp/Dev services ที่อาจเพิ่มในอนาคต
```

### Step 3: สร้างไฟล์ตามเทมเพลต
AI ต้องเขียนไฟล์ใหม่โดยใช้ **เทมเพลตด้านล่าง** และเติมข้อมูลที่ได้จาก Boss ลงไป

---

## 📄 TEMPLATE STANDARD

```powershell
# init-rules.ps1
# [PROJECT_NAME] - Unified Rule Management System (Registry + Installer)
# 
# 📌 SERVICE CONTEXT:
# Protocol   : [เช่น MQTT over TLS 1.2]
# Platform   : [เช่น ThingsBoard / EMQX]
# Format     : [เช่น topic: v1/{hub_id}/{device_type}/{sensor}]
# Notes      : [ข้อมูลเพิ่มเติมเกี่ยวกับ Service นี้]
#
# 🔧 OPTIONAL SERVICES (Uncomment เมื่อต้องการ):
# "analytics" = "$BASE_URL/[project]/service-rules/analytics/.service-rules.md"
# "gateway"   = "$BASE_URL/[project]/service-rules/gateway/.service-rules.md"

param (
    [Parameter(Mandatory = $true)]
    [string]$TargetName,

    [Parameter(Mandatory = $true)]
    [string]$OutPath
)

# --- RULES CATALOG (Registry) ---
# AI SHOULD maintain this list whenever rule URLs change.
$BASE_URL = "https://raw.githubusercontent.com/[GITHUB_USER]/[REPO_NAME]/main"

$RULES = @{
    # --- GLOBAL ---
    "company"  = "$BASE_URL/.cursorrules"

    # --- PROJECT LEVEL ---
    "project"  = "$BASE_URL/[project]/.project-rules.md"
    "dev"      = "$BASE_URL/[project]/.local-dev-rules.md"

    # --- SERVICE LEVEL ---
    "[service-name]" = "$BASE_URL/[project]/service-rules/[service-name]/.service-rules.md"
    # เพิ่ม Service ใหม่ที่นี่ตาม Format เดิม
}

# --- LOGIC ---
Write-Host "Starting Unified Rule Provisioning for: $TargetName"

if ($RULES.ContainsKey($TargetName)) {
    $Url = $RULES[$TargetName]
    Write-Host "Downloading [$TargetName] rules to $OutPath..."

    try {
        $ParentDir = Split-Path -Path $OutPath
        if ($ParentDir -and !(Test-Path -Path $ParentDir)) {
            New-Item -ItemType Directory -Path $ParentDir -Force | Out-Null
        }

        Invoke-WebRequest -Uri $Url -OutFile $OutPath -ErrorAction Stop
        Write-Host "Success: [$TargetName] installed successfully at $OutPath."
    }
    catch {
        Write-Host "Error: Failed to install [$TargetName]: $($_.Exception.Message)"
    }
}
else {
    Write-Host "Error: Target [$TargetName] not found in Registry." -ForegroundColor Red
}

Write-Host "Rule system synchronization complete."
```

---

## ✅ CHECKLIST ก่อนบันทึกไฟล์

- [ ] มี `SERVICE CONTEXT` comment บอก Protocol/Platform ของ Service
- [ ] มี `OPTIONAL SERVICES` comment บอก Service ที่อาจเพิ่มในอนาคต
- [ ] ทุก URL ใน `$RULES` ชี้ไปยัง Raw GitHub URL ที่ถูกต้อง
- [ ] มี `company` key ใน Registry เสมอ (ชี้ไปที่ `.cursorrules` ส่วนกลาง)
- [ ] ชื่อ Key ใน Registry ตรงกับที่ระบุไว้ใน `.cursorrules` → RULE PROVISIONING section

---
_Authorized by: AI Governance Board_
