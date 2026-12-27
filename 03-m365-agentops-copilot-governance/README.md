# Lab 03: Enterprise M365 Copilot Studio Governance, HITL & EvalOps

Reference architecture and sanitized governance kit for deploying **AI Agents inside Microsoft 365** (`Copilot Studio` + `Power Automate` + `Microsoft Purview` + `Entra ID`) with **zero external infrastructure** and full **`ISO/IEC 42001`** compliance.

## Architecture Principles
1. **Read-Only by Default:** Agents query Microsoft Graph using least-privilege `*.Read.All` permissions; zero autonomous write permissions.
2. **Human-in-the-Loop (HITL):** Every remediation (license reclamation, Team owner assignment, mailbox conversion) requires explicit approval via an **Adaptive Card in Microsoft Teams** (`adaptive_card_hitl.json`).
3. **Zero Oversharing:** Strict Entra ID ACL inheritance + Purview DLP policies blocking non-corporate connectors.
4. **EvalOps Gate:** 30-case golden & OWASP LLM adversarial test suite (`evalops_golden_30.csv`) required before promotion from `Dev/Test` to `Prod`.
