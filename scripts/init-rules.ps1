# init-rules.ps1
# Unified Rule Management System (Registry + Installer)

param (
    [Parameter(Mandatory=$true)]
    [string]$Target
)

# --- RULES CATALOG ---
$RULES = @{
    "company"  = "https://raw.githubusercontent.com/ululu37/device_node/main/.cursorrules"
    "project"  = "https://raw.githubusercontent.com/ululu37/device_node/main/.project-rules.md"
    "dev"      = "https://raw.githubusercontent.com/ululu37/device_node/main/.local-dev-rules.md"
    "backend"  = "https://raw.githubusercontent.com/ululu37/device_node/main/backend/.service-rules.md"
    "frontend" = "https://raw.githubusercontent.com/ululu37/device_node/main/frontend/.service-rules.md"
}

# --- TARGET MAPPING ---
$TARGETS = @{
    "company"  = ".cursorrules"
    "project"  = ".project-rules.md"
    "dev"      = ".local-dev-rules.md"
}

# --- LOGIC ---
Write-Host "Starting Unified Rule Provisioning for: $Target"

function Install-Rule($Key) {
    $Url = $RULES[$Key]
    if ($TARGETS.ContainsKey($Key)) {
        $Out = $TARGETS[$Key]
    } else {
        $Out = "$Key/.service-rules.md"
    }
    
    if ($Url) {
        Write-Host "Downloading [$Key] rules to $Out..."
        try {
            Invoke-WebRequest -Uri $Url -OutFile $Out -ErrorAction Stop
            Write-Host "Success: [$Key] installed."
        } catch {
            Write-Host "Error: Failed to install [$Key]: $($_.Exception.Message)"
        }
    }
}

if ($Target -eq "all") {
    $RULES.Keys | ForEach-Object { Install-Rule $_ }
} else {
    Install-Rule $Target
}

Write-Host "Rule system synchronization complete."
