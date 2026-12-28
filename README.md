# Cloud & AI Architecture Labs — Jhon Bryan Duran Oliva

Production-grade portfolio repository of **Cloud Architecture, Infrastructure as Code, DevSecOps, FinOps, and Enterprise AI Governance** labs. Each folder represents a reproducible, sanitized architecture pattern built with zero hardcoded credentials, automated security gates, and ISO compliance.

## Labs Index

| # | Lab | Core Stack | Focus |
|---|---|---|---|
| `01` | [AWS Secure Landing Zone Baseline](./01-aws-iac-policy-oidc/) | OpenTofu / Terraform · GitHub Actions OIDC · Checkov · KMS · S3 · AWS Budgets | Keyless CI/CD, Policy-as-Code, encrypted storage & FinOps guardrails |
| `02` | [Read-Only MCP Server & ISO/IEC 42001](./02-mcp-read-only-iso42001/) | Python · Model Context Protocol (JSON-RPC) · EvalOps · JSONL Audit | Least-privilege AI tool connectivity, token FinOps & automated EvalOps tests |
| `03` | [M365 AgentOps, HITL & EvalOps Governance](./03-m365-agentops-copilot-governance/) | Microsoft Copilot Studio · Power Automate HITL · Purview DLP · OWASP LLM | Zero-oversharing enterprise AI agents, Teams HITL cards & 30-test EvalOps gate |
| `04` | [Rust Parallel DNS Auditor & Read-Only MCP](./04-rust-dns-mcp-audit/) | Rust (zero-dependency `std`) · Parallel CLI · MCP JSON-RPC 2.0 | Single-binary email security auditor (MX/SPF/DMARC) & minimal-attack-surface MCP |

## Author
- **Jhon Bryan Duran Oliva** — Cloud Solutions Architect (AZ-305, AZ-104) & Senior AWS Cloud Engineer (SAA, CloudOps)
- LinkedIn: [linkedin.com/in/jhonduranoliva](https://www.linkedin.com/in/jhonduranoliva/)
