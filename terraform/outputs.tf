output "web_public_ip" {
  value = aws_instance.app.public_ip
}
output "web_url" {
  value = "http://${aws_instance.app.public_ip}"
}
output "ssh_user" {
  value = var.ssh_user
}
output "database_endpoint" {
  description = "RDS DNS hostname, without port, for hostname verification."
  value       = aws_db_instance.db.address
}
output "database_port" {
  value = aws_db_instance.db.port
}
output "database_name" {
  value = aws_db_instance.db.db_name
}
output "database_admin" {
  value = var.db_username
}
