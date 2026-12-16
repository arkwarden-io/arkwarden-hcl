locals {
  plain = <<EOT
hello
  indented line kept
EOT

  dashed = <<-EOT
      a
        b
    EOT

  with_interpolation = <<EOT
name = ${var.name}
%{ if var.enabled }on%{ else }off%{ endif }
%{ for x in var.items ~}
item ${x}
%{ endfor ~}
escaped $${not_interpolated} and %%{not_a_directive}
EOT

  contains_marker = <<EOT
a line with EOT in it
  EOT_not_the_end
EOT-also-not
EOT

  multi_line_interpolation = <<EOT
${
  upper(
    var.name
  )
}
EOT

  trailing_spaces = <<EOT
x
EOT
}

resource "t" "n" {
  body = <<-EOT
    a
  EOT
  next = "after"
}
