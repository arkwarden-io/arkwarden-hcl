locals {
  a = 1
  b = "x"
}

resource "t" "n" {
  policy = <<-EOT
    {
      "a": "${local.a}"
    }
  EOT
  c      = [
    1,
    2,
  ]
}
