# Security Policy

## Reporting a vulnerability

Email security reports to **security@rumenx.com**. Please do not open a public GitHub issue for an unpublished vulnerability.

Include what you observed, how to reproduce it, and the version you used. You should receive a first reply within two business days.

## Supported versions

| Version | Supported |
| ------- | --------- |
| 0.1.0-beta.1 | Yes |

## What this crate does

`rumenx-vcard` turns contact fields into a vCard document. It does not read a photo from disk, and it does not serve HTTP. The caller decides where the text goes.

Text written into the card is escaped. That does not replace checks in the application that sends the file.

Keep dependencies current with `make audit` and the Dependabot pull requests.
