variable "aws_region" {
  type        = string
  description = "AWS region enabled by the Learner Lab."
  default     = "us-west-2"
}

variable "vpc_cidr" {
  type        = string
  description = "IPv4 /16 network subdivided into the public and database /24s."
  default     = "10.0.0.0/16"
  validation {
    condition     = can(cidrnetmask(var.vpc_cidr)) && endswith(var.vpc_cidr, "/16")
    error_message = "Use an IPv4 /16 CIDR."
  }
}

variable "ssh_cidr" {
  type        = string
  description = "Administrator's public IPv4 CIDR allowed to SSH, preferably a /32."
  validation {
    condition     = can(cidrnetmask(var.ssh_cidr)) && !endswith(var.ssh_cidr, "/0")
    error_message = "Specify a restricted administrator IPv4 CIDR."
  }
}

variable "public_key_path" {
  type        = string
  description = "Path on the workstation to the public SSH key."
  default     = "~/.ssh/id_ed25519.pub"
}

variable "ssh_user" {
  type        = string
  description = "SSH login provided by the selected image."
  default     = "ubuntu"
}

variable "ami_id" {
  type        = string
  description = "Explicit x86-64 AMI override. Null discovers Canonical Ubuntu 22.04."
  default     = null
}

variable "instance_type" {
  type        = string
  description = "Lab-approved x86-64 EC2 instance type."
  default     = "t3.micro"
}

variable "db_instance_class" {
  type        = string
  description = "Available MariaDB Single-AZ RDS instance class."
  default     = "db.t3.micro"
}

variable "db_engine_version" {
  type        = string
  description = "MariaDB engine version or supported major.minor series."
  default     = "11.4"
}

variable "db_allocated_storage" {
  type        = number
  description = "Encrypted general-purpose SSD storage in GiB."
  default     = 20
  validation {
    condition     = var.db_allocated_storage >= 20 && floor(var.db_allocated_storage) == var.db_allocated_storage
    error_message = "Use at least 20 whole GiB."
  }
}

variable "db_backup_retention" {
  type        = number
  description = "Automated backup retention in days (zero disables backups)."
  default     = 1
  validation {
    condition     = var.db_backup_retention >= 0 && var.db_backup_retention <= 35 && floor(var.db_backup_retention) == var.db_backup_retention
    error_message = "Retention must be a whole number from 0 to 35."
  }
}

variable "db_name" {
  type        = string
  description = "Application database created by RDS."
  default     = "jokedb"
  validation {
    condition     = can(regex("^[A-Za-z][A-Za-z0-9]{0,63}$", var.db_name))
    error_message = "Use a database name beginning with a letter and containing only letters and digits."
  }
}

variable "db_username" {
  type        = string
  description = "RDS provisioning user. Ansible creates a separate application account."
  default     = "jokedbadmin"
  validation {
    condition     = can(regex("^[A-Za-z][A-Za-z0-9]{0,15}$", var.db_username)) && var.db_username != "jokedbapp"
    error_message = "Choose a distinct master username of up to 16 alphanumeric characters starting with a letter."
  }
}

variable "db_password" {
  type        = string
  sensitive   = true
  description = "RDS master password supplied through TF_VAR_db_password."
  validation {
    condition     = can(regex("^[!-~]{8,41}$", var.db_password)) && !can(regex("[/@\"]", var.db_password))
    error_message = "Use 8–41 printable ASCII characters excluding spaces, slash, double quote and at sign."
  }
}

variable "final_snapshot_identifier" {
  type        = string
  description = "Unique final snapshot name. Null permits permanent deletion without a final snapshot."
  default     = null
}

variable "db_port" {
  type        = number
  description = "MariaDB TCP port shared by RDS, the EC2-to-RDS rule, and the inventory."
  default     = 3306
  validation {
    condition     = var.db_port >= 1150 && var.db_port <= 65535 && floor(var.db_port) == var.db_port
    error_message = "Use a whole-number RDS MariaDB port between 1150 and 65535."
  }
}
