provider "aws" {
  region = var.aws_region
  default_tags {
    tags = {
      Project   = "ref-card-03"
      ManagedBy = "OpenTofu"
    }
  }
}
