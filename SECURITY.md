# Security Policy

`@arkwarden/hcl-parser` parses Terraform files inside ArkWarden Refactor and ArkWarden Diagram, often in
customer CI on code from pull requests. So a parser bug matters: input that makes it hang, crash or
use unbounded memory, a file it reads differently from Terraform (a finding at the wrong line, or a
block it misses), or a compromised release.

## Reporting a vulnerability

**Do not open a public issue for security vulnerabilities.**

Report privately via GitHub's [private vulnerability reporting](https://github.com/arkwarden-io/arkwarden-hcl-parser/security/advisories/new)
(Security → Report a vulnerability). Include the affected version, the input that shows the problem
and what you expected.
