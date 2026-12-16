# Astral characters take two UTF-16 units: the columns and offsets after them
# are where a JavaScript string puts them, not where a code point count does.
locals {
  face  = "😀😀" # 😀
  mixed = "é😀日本"
  after = 1
}

resource "aws_s3_bucket" "😀-bucket" {
  tags = { "😀" = "𝒳", Name = "日本語" }
}
