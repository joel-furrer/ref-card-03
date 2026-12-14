resource "aws_db_subnet_group" "db" {
  name_prefix = "jokedb-"
  subnet_ids  = aws_subnet.private[*].id
  tags        = { Name = "jokedb-private" }
}

resource "aws_db_instance" "db" {
  identifier_prefix         = "jokedb-"
  engine                    = "mariadb"
  engine_version            = var.db_engine_version
  instance_class            = var.db_instance_class
  allocated_storage         = var.db_allocated_storage
  storage_type              = "gp3"
  storage_encrypted         = true
  db_name                   = var.db_name
  username                  = var.db_username
  password                  = var.db_password
  port                      = var.db_port
  multi_az                  = false
  publicly_accessible       = false
  db_subnet_group_name      = aws_db_subnet_group.db.name
  vpc_security_group_ids    = [aws_security_group.db.id]
  backup_retention_period   = var.db_backup_retention
  skip_final_snapshot       = var.final_snapshot_identifier == null
  final_snapshot_identifier = var.final_snapshot_identifier
  monitoring_interval       = 0
  tags                      = { Name = "jokedb-data" }
}
