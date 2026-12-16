resource "quote\"d" "back\\slash" {}
resource "tab\there" "new\nline" {}
resource "\u00e9" "\U0001F600" {}
resource "$${not_interpolated}" "%%{not_a_directive}" {}
locals {
  a = "say \"hi\" \\ \n \t \u00e9 \U0001F600 $${x} %%{y}"
}
