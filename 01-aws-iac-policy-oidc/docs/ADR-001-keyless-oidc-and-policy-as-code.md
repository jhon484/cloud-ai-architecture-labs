# ADR-001: Keyless CI/CD Authentication (OIDC) & Policy-as-Code Gate

- **Status:** Accepted
- **Author:** Jhon Bryan Duran Oliva (Cloud Solutions Architect)

## Context
Traditional CI/CD pipelines rely on long-lived IAM User Access Keys (`AWS_ACCESS_KEY_ID` / `AWS_SECRET_ACCESS_KEY`) stored as repository secrets. Leaked static keys are one of the leading causes of cloud account compromise. Additionally, manual security reviews fail to catch misconfigured storage buckets or unencrypted resources before deployment.

## Decision
1. **Keyless OIDC Federation:** GitHub Actions authenticates to AWS using short-lived STS tokens via `aws_iam_openid_connect_provider` (`token.actions.githubusercontent.com`), scoped strictly to `repo:<owner/repo>:*`.
2. **Shift-Left Policy-as-Code:** Every Pull Request and push runs `tofu fmt`, `tofu validate`, and **Checkov** (`soft_fail: false`) before any AWS credentials are assumed.
3. **FinOps Guardrails by Default:** All S3 buckets enforce KMS CMK encryption + `BucketKeyEnabled` + 30-day `STANDARD_IA` tiering, paired with an automated AWS Budget alert at 80% actual / 100% forecasted spend.

## Alternatives Considered
- **Static IAM User Keys in GitHub Secrets:** Rejected due to rotation overhead and blast-radius risk.
- **Post-deploy AWS Config remediation only:** Rejected because catching non-compliant IaC in CI is cheaper and faster than remediating live resources.

## Consequences
- **Security:** Zero static IAM keys to rotate or leak; non-compliant PRs fail automatically in CI.
- **Cost:** `$0/month` for OIDC, IAM, and GitHub Actions validation; KMS CMK (`$1/month` if applied in live AWS) + S3 pay-as-you-go.
- **Operations:** Minimal onboarding friction—requires only setting the `AWS_ROLE_ARN` repository variable after initial bootstrap.
