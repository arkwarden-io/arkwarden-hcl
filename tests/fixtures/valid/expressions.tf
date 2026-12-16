locals {
  numbers   = [0, 1, 1.5, 1e3, 1.5e-3, 1 == 1 ? 1 : 2]
  legacy    = [var.list.0, var.list.1.name, var.list.*.name, var.list[0].1]
  splat     = [for x in var.l : x.a if x.b != null]
  map       = { for k, v in var.m : k => v... }
  cond      = var.a ? var.b : var.c
  ops       = 1 + 2 * 3 - 4 / 5 % 6 && !true || false
  fn        = provider::tf::fn(var.a, var.b...)
  multiline = merge(
    var.a,
    { b = 1 },
  )
  object = {
    a = 1, b = 2
    "c d" = 3
    (var.k) = 4
  }
  ellipsis = merge(var.maps...
  )
  index = var.m["k"][0]
  é     = 1
  日本    = 2
  a-b   = 3
}
