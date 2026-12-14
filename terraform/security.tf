resource "aws_security_group" "app" {
  name_prefix = "jokedb-web-"
  description = "Public HTTP and restricted management access"
  vpc_id      = aws_vpc.main.id
  ingress {
    description = "Administrator SSH"
    from_port   = 22
    to_port     = 22
    protocol    = "tcp"
    cidr_blocks = [var.ssh_cidr]
  }
  ingress {
    description = "Nginx HTTP"
    from_port   = 80
    to_port     = 80
    protocol    = "tcp"
    cidr_blocks = ["0.0.0.0/0"]
  }
  egress {
    description = "Package downloads and database access"
    from_port   = 0
    to_port     = 0
    protocol    = "-1"
    cidr_blocks = ["0.0.0.0/0"]
  }
  lifecycle {
    create_before_destroy = true
  }
  tags = { Name = "jokedb-web" }
}

resource "aws_security_group" "db" {
  name_prefix = "jokedb-db-"
  description = "MariaDB accessible only from the application"
  vpc_id      = aws_vpc.main.id
  ingress {
    description     = "MariaDB from web EC2"
    from_port       = var.db_port
    to_port         = var.db_port
    protocol        = "tcp"
    security_groups = [aws_security_group.app.id]
  }
  lifecycle {
    create_before_destroy = true
  }
  tags = { Name = "jokedb-db" }
}
