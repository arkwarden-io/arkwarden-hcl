variable "a" {}
variable "b" { default = 1 }
module "m" { source = "./m" }
locals {}
terraform {
  required_providers {
    aws = {
      source  = "hashicorp/aws"
      version = ">= 5.0"
    }
  }
}
resource "aws_instance" "web" {
  dynamic "ebs_block_device" {
    for_each = var.disks
    content {
      device_name = ebs_block_device.value
    }
  }
  lifecycle { ignore_changes = [tags] }
}
