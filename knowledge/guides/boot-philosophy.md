# 🧠 Bootstrapping Philosophy: AI as Orchestrator

This guide defines the core philosophy behind ModulaIOT's project initialization and maintenance.

## 🏛️ Core Principle
**The AI is the system orchestrator.** Tools (scripts) and Rules (docs) exist as resources for the AI to fulfill its duties. The logic for *how* to use these resources lives in the **Global Rules (.cursorrules)**.

## 🔑 Key Concepts

### 1. Minimal Entry Points (Seeds)
A project should be capable of bootstrapping from a single "Seed" file.
- **Rules Seed**: Placing `.cursorrules` tells the AI everything it needs to know to reach out and pull the rest of the infrastructure.
- **Tool Seed**: Placing `init-rules.ps1` allows the AI to immediately see the registry of available rules and fetch them.

### 2. Instruction over Hardcoding
We prefer explaining *how* to build the system to the AI in the `.cursorrules` rather than hardcoding complex bootstrap logic into scripts. This allows for:
- **Flexibility**: AI can adapt to different environments or missing tools.
- **Transparency**: Humans and AIs can read the rules to understand the system flow.
- **Economy**: Reduces the need for large, complex scripts that require maintenance.

### 3. Rule Provisioning
Rules are tiered (Global -> Project -> Service). The AI's primary job during initialization is to:
1.  Identify the project/service type.
2.  Locate the corresponding rules (via `init-rules.ps1`).
3.  Load them into the context.
4.  Execute development according to those rules.

## 🚀 Execution Strategy
When starting a new service (e.g., an IoT Device), the AI reads the `init-rules.ps1` for rule URLs. These rules describe the MQTT format, platforms, and stack. By loading these *before* writing code, the AI "knows everything" about the intended implementation from the first line.

---
_Authorized by: AI Governance Board_
