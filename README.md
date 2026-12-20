# CLOGD — Compact Log Directives

**Keep your sinks unclogged.**

CLOGD is a framework-agnostic specification for configuring logging through
environment variables: which sinks receive logs, and per sink which channels,
levels, fields and messages get through.

It extends the familiar `RUST_LOG` / tracing `EnvFilter` syntax with sinks,
named groups, `|` alternatives, glob channels and field filters, so one
string can do what usually takes a logging config file.

> **Status:** 0.1.0-draft. The syntax may still change.
