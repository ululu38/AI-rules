# 📘 KB-002: How to Create Init Scripts

## 🎯 OBJECTIVE
To define the standard for building PowerShell-based initialization scripts (`init-*.ps1`) that automate rule management and project setup.

## 🧱 ARCHITECTURE STANDARDS

### 1. Minimalist Design
- Scripts should be "Pure Downloaders" or "Pure Orchestrators".
- Logic should be derived from the **Corporate Rules** or **Knowledge Index**.

### 2. Required Parameters
All Init scripts must include:
- `$TargetName`: The ID/Name of the resource to fetch.
- `$OutPath`: The exact local destination for the resource.

### 3. Error Handling
- Use `try/catch` for `Invoke-WebRequest`.
- Check and create destination directories automatically.

## 🛠️ PROCEDURE

### 1. Define the Registry
- Create a hash table `$RULES` mapping IDs to URLs.

### 2. Main Execution Loop
- Check if the requested `$TargetName` exists in the registry.
- Extract the `$Url`.
- Execute the download.

### 3. Verification
- Use `Test-Path` to ensure the file arrived.
- Report status to the console.

## 📝 EXAMPLE SNIPPET
```powershell
param ($TargetName, $OutPath)
$RULES = @{ "test" = "http://example.com/rule.md" }
if ($RULES.ContainsKey($TargetName)) {
    Invoke-WebRequest -Uri $RULES[$TargetName] -OutFile $OutPath
}
```

---
