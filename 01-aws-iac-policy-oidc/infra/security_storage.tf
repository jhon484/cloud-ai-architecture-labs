data "aws_iam_policy_document" "kms_s3_policy" {
  #checkov:skip=CKV_AWS_109:AWS KMS key policy grants root administrative control scoped to this CMK
  #checkov:skip=CKV_AWS_111:AWS KMS key policy grants root write/lifecycle control scoped to this CMK
  #checkov:skip=CKV_AWS_356:AWS KMS key policies mandate Resource="*" to reference the key itself
  statement {
    sid    = "EnableIAMRootPermissions"
    effect = "Allow"
    principals {
      type        = "AWS"
      identifiers = ["arn:aws:iam::${data.aws_caller_identity.current.account_id}:root"]
    }
    actions   = ["kms:*"]
    resources = ["*"]
  }
}

resource "aws_kms_key" "storage" {
  description             = "CMK for ${var.project_name}-${var.environment} S3 encryption"
  deletion_window_in_days = 30
  enable_key_rotation     = true
  policy                  = data.aws_iam_policy_document.kms_s3_policy.json
}

resource "aws_kms_alias" "storage" {
  name          = "alias/${var.project_name}-${var.environment}-storage"
  target_key_id = aws_kms_key.storage.key_id
}

#tfsec:ignore:aws-s3-enable-bucket-logging -- Dedicated access-log bucket omitted in minimal Free-Tier lab
resource "aws_s3_bucket" "data_zone" {
  bucket = "${var.project_name}-${var.environment}-secure-zone-${data.aws_caller_identity.current.account_id}"
}

resource "aws_s3_bucket_public_access_block" "data_zone" {
  bucket = aws_s3_bucket.data_zone.id

  block_public_acls       = true
  block_public_policy     = true
  ignore_public_acls      = true
  restrict_public_buckets = true
}

resource "aws_s3_bucket_versioning" "data_zone" {
  bucket = aws_s3_bucket.data_zone.id

  versioning_configuration {
    status = "Enabled"
  }
}

resource "aws_s3_bucket_server_side_encryption_configuration" "data_zone" {
  bucket = aws_s3_bucket.data_zone.id

  rule {
    apply_server_side_encryption_by_default {
      kms_master_key_id = aws_kms_key.storage.arn
      sse_algorithm     = "aws:kms"
    }
    bucket_key_enabled = true
  }
}

# FinOps Lifecycle: transition cold objects to Standard-IA and expire incomplete multipart uploads
resource "aws_s3_bucket_lifecycle_configuration" "data_zone" {
  bucket = aws_s3_bucket.data_zone.id

  rule {
    id     = "finops-cost-tiering"
    status = "Enabled"

    abort_incomplete_multipart_upload {
      days_after_initiation = 7
    }

    transition {
      days          = 30
      storage_class = "STANDARD_IA"
    }

    noncurrent_version_expiration {
      noncurrent_days = 90
    }
  }
}
