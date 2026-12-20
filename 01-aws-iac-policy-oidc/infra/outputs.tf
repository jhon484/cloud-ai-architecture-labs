output "github_actions_role_arn" {
  description = "IAM Role ARN to configure in GitHub Actions OIDC"
  value       = aws_iam_role.github_actions_iac.arn
}

output "kms_key_arn" {
  description = "Customer Managed KMS Key ARN"
  value       = aws_kms_key.storage.arn
}

output "secure_bucket_name" {
  description = "Hardened S3 bucket with KMS encryption and FinOps lifecycle"
  value       = aws_s3_bucket.data_zone.bucket
}
