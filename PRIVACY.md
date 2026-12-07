# Privacy Statement — psuctl

**Effective date:** 2026-12-07
**Product:** psuctl (formerly ka3005p) — command-line tool, Rust library and Python module to control
bench power supplies over a serial port
**Publisher:** Blessia · blessini.com
**Contact:** blessia AT blessini.com

## The short version

psuctl does not collect, store, transmit or share any personal data. It has no server, no account, no
telemetry and no network connection: it talks only to the power supply on the serial port you give it
(or the one it finds by its USB ids).

## What psuctl does on your machine

| What | Where | Leaves your machine? |
| :--- | :--- | :--- |
| Commands to and replies from the power supply | the serial port (USB or RS232) | no |
| Log messages, only if you set `RUST_LOG` | your terminal | no |
| A crash report, only if psuctl crashes | a file in your temp folder; the path is printed | no — you decide whether to send it to anyone |

## How you get psuctl — those services, not psuctl

psuctl is installed with the standard tools and stores of each platform. Downloading it is a request from
your machine to that service, under that service's own privacy policy; psuctl does not see or log it:

| You use | The download comes from | Privacy policy |
| :--- | :--- | :--- |
| `cargo install psuctl` | crates.io (Rust Foundation) | <https://foundation.rust-lang.org/policies/privacy-policy/> |
| `pip install psuctl` | PyPI (Python Software Foundation) | <https://policies.python.org/pypi.org/Privacy-Notice/> |
| a file from the Releases page | GitHub | <https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement> |
| the Microsoft Store | Microsoft | <https://privacy.microsoft.com/privacystatement> |

These services may record what any download records, such as your IP address and the version you
installed. That data is theirs, not the Maintainer's.

## Updates

psuctl does not check for updates and has no auto-updater: you update it with the same tool you
installed it with. If an update check is added later, this statement will say first what it sends and
to whom.

## How releases are made

Every release is built and published by automated scripts on GitHub Actions from the public source code;
each release lists the SHA-256 checksum of every file (`SHA256SUMS.txt`), so you can check that a
download is the published file.

## Your rights

Since psuctl collects no personal data, there is nothing to request, correct or delete. To remove
psuctl, uninstall it with the tool you installed it with.

## Changes to this statement

If this statement changes in a material way, the effective date above is updated.
