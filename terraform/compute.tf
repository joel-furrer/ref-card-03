data "aws_ami" "ubuntu" {
  count       = var.ami_id == null ? 1 : 0
  most_recent = true
  owners      = ["099720109477"]
  filter {
    name   = "name"
    values = ["ubuntu/images/hvm-ssd/ubuntu-jammy-22.04-amd64-server-*"]
  }
  filter {
    name   = "architecture"
    values = ["x86_64"]
  }
  filter {
    name   = "virtualization-type"
    values = ["hvm"]
  }
  filter {
    name   = "root-device-type"
    values = ["ebs"]
  }
}

resource "aws_key_pair" "ssh" {
  key_name_prefix = "jokedb-"
  public_key      = trimspace(file(pathexpand(var.public_key_path)))
  lifecycle {
    create_before_destroy = true
  }
}

resource "aws_instance" "app" {
  ami                         = var.ami_id != null ? var.ami_id : data.aws_ami.ubuntu[0].id
  instance_type               = var.instance_type
  subnet_id                   = aws_subnet.public.id
  associate_public_ip_address = true
  vpc_security_group_ids      = [aws_security_group.app.id]
  key_name                    = aws_key_pair.ssh.key_name
  root_block_device {
    encrypted   = true
    volume_type = "gp3"
    volume_size = 12
  }
  metadata_options {
    http_tokens = "required"
  }
  lifecycle {
    ignore_changes = [ami]
  }
  tags = { Name = "jokedb-web" }
}
