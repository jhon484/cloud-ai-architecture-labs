# 01 — AWS Secure Landing Zone Baseline (OpenTofu / Terraform + Checkov + OIDC)

Demonstrates **keyless CI/CD authentication**, **Policy-as-Code security gates**, **KMS-encrypted S3 storage with FinOps lifecycle tiering**, and **AWS Budgets**.

## Architecture Highlights
- **Zero Static Credentials (OIDC):** GitHub Actions assumes an AWS IAM Role via `sts:AssumeRoleWithWebIdentity` scoped to `jhon484/cloud-ai-architecture-labs` (`infra/oidc_github.tf`).
- **Hardened Storage & Encryption:** Customer-Managed KMS Key with automatic annual rotation (`enable_key_rotation = true`) + S3 Bucket with full Public Access Block, Versioning, SSE-KMS (`bucket_key_enabled = true`), and 30-day `STANDARD_IA` lifecycle (`infra/security_storage.tf`).
- **FinOps Guardrail:** Monthly AWS Budget alerting at 80% actual and 100% forecasted spend (`infra/finops_budget.tf`).
- **Policy-as-Code CI/CD:** Automated `tofu fmt`, `tofu validate`, and **Checkov** scan on every Pull Request (`/.github/workflows/iac-security-ci.yml`).
- **Architecture Governance:** Documented in [ADR-001](./docs/ADR-001-keyless-oidc-and-policy-as-code.md).

## Local Validation ($0 Cost)
```bash
cd 01-aws-iac-policy-oidc/infra
cp terraform.tfvars.example terraform.tfvars
tofu init -backend=false   # or: terraform init -backend=false
tofu fmt -check
tofu validate
```
