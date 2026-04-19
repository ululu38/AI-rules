# init-rules.ps1
# Unified Rule Management System (Registry + Installer)

param (
    [Parameter(Mandatory = $true)]
    [string]$TargetName,
    
    [Parameter(Mandatory = $true)]
    [string]$OutPath
)

# --- RULES CATALOG (Registry) ---
# AI SHOULD maintain this list whenever rule URLs change.
$BASE_URL = "https://raw.githubusercontent.com/ululu37/AI-rules/main"

$RULES = @{
    "company"  = "$BASE_URL/.cursorrules"
    "project"  = "$BASE_URL/iot/.project-rules.md"
    "dev"      = "$BASE_URL/iot/.local-dev-rules.md"
    "backend"  = "$BASE_URL/iot/service-rules/backend/.service-rules.md"
    "frontend" = "$BASE_URL/iot/service-rules/frontend/.service-rules.md"
}

# --- LOGIC ---
Write-Host "Starting Unified Rule Provisioning for: $TargetName"

if ($RULES.ContainsKey($TargetName)) {
    $Url = $RULES[$TargetName]
    Write-Host "Downloading [$TargetName] rules to $OutPath..."
    
    try {
        # ตรวจสอบและสร้างโฟลเดอร์ปลายทางถ้ายังไม่มี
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
