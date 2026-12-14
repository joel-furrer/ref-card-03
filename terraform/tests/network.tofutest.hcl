mock_provider "aws" {
  mock_data "aws_availability_zones" {
    defaults = { names = ["example-a", "example-b"] }
  }
}

variables {
  ssh_cidr        = "192.0.2.1/32"
  public_key_path = "tests/mock.pub"
  db_password     = substr(filesha256("tests/mock.pub"), 0, 24)
  ami_id          = "ami-0123456789abcdef0"
}

run "lab_topology" {
  command = plan
  assert {
    condition = (aws_subnet.public.cidr_block == "10.0.0.0/24" &&
      aws_subnet.private[*].cidr_block == ["10.0.10.0/24", "10.0.11.0/24"] &&
    length(distinct(aws_subnet.private[*].availability_zone)) == 2)
    error_message = "Place the private /24s in distinct availability zones."
  }
  assert {
    condition     = !aws_db_instance.db.publicly_accessible && !aws_db_instance.db.multi_az && aws_db_instance.db.storage_encrypted
    error_message = "RDS must be private, encrypted and Single-AZ."
  }
  assert {
    condition     = toset([for rule in aws_security_group.app.ingress : rule.from_port]) == toset([22, 80]) && aws_instance.app.metadata_options[0].http_tokens == "required"
    error_message = "Expose only SSH and HTTP and require IMDSv2."
  }
}
