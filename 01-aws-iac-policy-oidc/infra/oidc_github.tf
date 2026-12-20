data "aws_caller_identity" "current" {}

# Keyless GitHub Actions authentication via OIDC (eliminates static IAM Access Keys)
resource "aws_iam_openid_connect_provider" "github" {
  url             = "https://token.actions.githubusercontent.com"
  client_id_list  = ["sts.amazonaws.com"]
  thumbprint_list = ["6938fd4d98bab03faadb97b34396831e3780aea1", "1c58a3a8518e8759bf075b76b750d4f2df264fcd"]
}

data "aws_iam_policy_document" "github_oidc_assume" {
  statement {
    effect  = "Allow"
    actions = ["sts:AssumeRoleWithWebIdentity"]

    principals {
      type        = "Federated"
      identifiers = [aws_iam_openid_connect_provider.github.arn]
    }

    condition {
      test     = "StringEquals"
      variable = "token.actions.githubusercontent.com:aud"
      values   = ["sts.amazonaws.com"]
    }

    # Restrict assumption strictly to the target GitHub repository
    condition {
      test     = "StringLike"
      variable = "token.actions.githubusercontent.com:sub"
      values   = ["repo:${var.github_repo}:*"]
    }
  }
}

resource "aws_iam_role" "github_actions_iac" {
  name               = "${var.project_name}-${var.environment}-gha-iac-role"
  assume_role_policy = data.aws_iam_policy_document.github_oidc_assume.json
  description        = "Keyless OIDC role for GitHub Actions IaC plan/apply"
}

# Least-privilege read-only policy for CI plan validation (expand scope per workload)
data "aws_iam_policy_document" "iac_plan_readonly" {
  statement {
    effect = "Allow"
    actions = [
      "s3:Get*",
      "s3:List*",
      "kms:DescribeKey",
      "kms:GetKeyPolicy",
      "kms:GetKeyRotationStatus",
      "iam:GetRole",
      "iam:GetOpenIDConnectProvider",
      "budgets:ViewBudget"
    ]
    resources = ["*"]
  }
}

resource "aws_iam_role_policy" "iac_plan_readonly" {
  name   = "${var.project_name}-${var.environment}-iac-plan-ro"
  role   = aws_iam_role.github_actions_iac.id
  policy = data.aws_iam_policy_document.iac_plan_readonly.json
}
