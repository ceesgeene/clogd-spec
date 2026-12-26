# CLOGD — Compact Log Directives

**Keep your sinks unclogged.**

Applications log to several places at once: stderr, a file, a table in their
own database, an error tracker, a log store. Which records go where is a
deployment question, not a code question: a test environment wants debug output
for one channel, acceptance a quiet error tracker, production only warnings and
up, and a CLI job something different from a web request. Yet every logging
library answers it in its own configuration format, usually in code, so
changing it means a new build.

Conventions exist only for levels, and only within one ecosystem: Rust's
`RUST_LOG`, npm's `DEBUG`, the common `LOG_LEVEL`. There is no cross-language
way to route one application's records to several sinks, with levels per
channel.

## Goal

A small standard for that routing, configured through environment variables:
which sinks are active, and per sink which records reach it. It should be

- **the same everywhere:** a value means the same in every language and
  framework, so operators learn one syntax for a whole platform;
- **small:** implementable from the specification and its tests alone;
- **cheap:** parsed once at startup, and for most records a level comparison;
- **predictable:** defaults, environment and overrides combine in one way, and a
  typo produces a diagnostic, not silence.

Out of scope: log formats, transports, collectors, and how a sink writes a
record.

> **Status:** no specification yet.

## License

MIT; see [LICENSE](LICENSE).
