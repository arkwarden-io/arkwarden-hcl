locals {
  across_lines = "a ${
    var.b
  } c"
  directive = "%{ if var.x }yes%{ else }no%{ endif }"
  loop      = "%{ for i in var.l }${i},%{ endfor }"
  nested    = "outer ${"inner ${var.x}"} end"
  strip     = "a ${~ var.b ~} c"
  dollar    = "price: $5 and 100%"
  tail      = "x$"
}
