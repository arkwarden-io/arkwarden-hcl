# hash
// slashes
/* block */
/* block
   over lines */
locals {
  a = 1 # trailing
  b = 2 // trailing
  c = 3 /* inline */
  d = /* before value */ 4
  e = "# not a comment" # but this is
  f = "// not either"
}
resource "t" "n" {} # after a one-line block
