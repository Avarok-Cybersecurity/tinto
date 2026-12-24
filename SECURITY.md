# Security Policy

## Supported versions

| Version | Supported |
|---|---|
| default branch (`main`) | yes |
| latest 0.x minor | yes |
| anything else | no |

Security fixes ship in a patch release of the latest minor version.

## Reporting a vulnerability

Please report privately, not in a public issue: open a private security advisory at
<https://github.com/Avarok-Cybersecurity/tinto/security/advisories/new>.

Include the tinto version or commit, the Rust version, and a minimal program that shows
the problem. Expect an acknowledgement within a few days. Fixes are developed privately and
disclosed with the patched release, crediting the reporter unless you prefer otherwise.

## Threat model

tinto formats text with ANSI SGR escape sequences. It performs no I/O of its own except reading
the colour environment variables (`CLICOLOR_FORCE`, `NO_COLOR`, `CLICOLOR`) and asking whether
standard output is a terminal. The crate source forbids `unsafe` code outside the one Windows
console call documented in `docs/DESIGN.md`.

**In scope:**

- memory unsafety of any kind, including in a dependency we rely on;
- a panic while formatting any input string, colour or style combination, or format spec;
- output that contains escape bytes other than the SGR sequence tinto writes plus the input
  as given (tinto never adds a control sequence the caller did not ask for);
- unbounded memory growth or a hang for finite input.

**Out of scope:**

- Escape sequences already present in the input. tinto passes input through unchanged, as
  colored does; sanitise untrusted text before colouring it.
- Behaviour that matches colored 3.1.1 and is documented in `docs/COMPAT.md`.
