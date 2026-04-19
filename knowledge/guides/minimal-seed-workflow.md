# 🛰️ Minimal Seed Workflow

This guide explains how to initialize or repair a project's AI governance system using a single "Seed" file.

## 🏁 Overview
The "Minimal Seed" approach allows you to start a new project by dropping either the `.cursorrules` file or the `init-rules.ps1` script into a folder. The AI sees the seed and automatically builds the rest of the workspace according to the instructions in the rules.

## 🛠️ Step-by-Step Initialization

### Scenario A: Script-Led Initialization
1.  **Preparation**: Place `init-rules.ps1` in the `scripts/` folder.
2.  **Instruction**: Tell the AI: "Initialize this project using the script."
3.  **AI Action**: 
    - AI reads the `$RULES` registry in the script.
    - AI fetches the requested rules (Project/Dev/Service).
    - AI creates standardized directories (`.skills`, `.knowledge`).

### Scenario B: Rule-Led Initialization
1.  **Preparation**: Place the global `.cursorrules` in the root folder.
2.  **Instruction**: Tell the AI: "Set up this project."
3.  **AI Action**: 
    - AI reads **Section: 🚀 BOOT STEP** in `.cursorrules`.
    - AI downloads `scripts/init-rules.ps1` from GitHub.
    - AI proceeds with Scenario A logic.

## 🔄 Self-Healing
If any governance file is missing, the AI should refer to the **BOOT STEP** section in `.cursorrules` to determine how to recover the missing component (e.g., re-downloading scripts or re-fetching rules).

---
_Authorized by: AI Governance Board_
