variable "aws_region" {
  description = "AWS region for the landing zone baseline"
  type        = string
  default     = "us-east-1"
}

variable "project_name" {
  description = "Project prefix for resource naming"
  type        = string
  default     = "cloud-lab-baseline"
}

variable "environment" {
  description = "Deployment environment (dev, stg, prod)"
  type        = string
  default     = "dev"

  validation {
    condition     = contains(["dev", "stg", "prod"], var.environment)
    error_message = "Environment must be one of: dev, stg, prod."
  }
}

variable "github_repo" {
  description = "GitHub repository allowed to assume the OIDC role (format: owner/repo)"
  type        = string
  default     = "jhon484/cloud-ai-architecture-labs"
}

variable "monthly_budget_limit_usd" {
  description = "Monthly FinOps budget threshold in USD"
  type        = string
  default     = "25"
}

variable "alert_email" {
  description = "Email address for FinOps budget notifications"
  type        = string
  default     = "jhonduran@protonmail.com"
}
