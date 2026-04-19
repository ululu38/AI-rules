# 📘 KB-001: How to Create Project Rules

## 🎯 OBJECTIVE
To provide a consistent framework for creating project-level governance rules (`.project-rules.md`) that bridge the gap between global corporate policies and service-specific technical rules.

## 📋 PREREQUISITES
- Corporate Rules (`.cursorrules`) must be understood.
- Project Scope must be defined (e.g., IoT, Web, Mobile).

## 🛠️ PROCEDURE

### 1. Analysis Phase
- Identify the core business logic of the project.
- Identify sensitive components (e.g., MQTT, Database secrets).
- Define "immutable" aspects (e.g., "The Hub ID must always be 8 digits").

### 2. Drafting the Scale
- Create a file named `.project-rules.md` in the root.
- Use **Markdown** format with clear headers.

### 3. Required Sections
Every Project Rule file MUST include:
- **Project Vision**: 1 sentence summary.
- **Architectural Constraints**: (e.g., "Must use Redis for sessions").
- **Collaboration Standards**: How services talk to each other.
- **Naming Conventions**: Global prefixes for resources.

### 4. Integration
- Reference the project rule in `.cursorrules` routing.
- Ensure all services know how to locate this file.

## 🛑 SAFETY CHECK
- **Do NOT** duplicate rules from `.cursorrules`. Inherit them.
- **Do NOT** hardcode environment-specific variables here.

---
