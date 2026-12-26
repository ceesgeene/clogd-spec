# CLOGD — Compact Log Directives

**Keep your sinks unclogged.**

CLOGD is a framework-agnostic specification for configuring logging through
environment variables: which sinks are active, and per sink the level it logs
at.

```bash
LOG_SINKS=stderr,sentry
LOG_STDERR=info
LOG_SENTRY=error
```

- `LOG_SINKS` turns on two sinks.
- stderr gets `info` and up; Sentry gets `error` and up.

Levels are OpenTelemetry severity numbers.

> **Status:** 0.1.0-draft. The syntax may still change.

CLOGD is pronounced like "clogged" and written CLOGD, or `clogd` in package
names; in conversation, "log directives" is fine. It is not a daemon, and it is
unrelated to CLEF (Serilog's Compact Log Event Format): CLEF defines what a log
event looks like, CLOGD decides which events reach which sink.

## This repository

```
clogd-spec/
├── spec/
│   ├── *.md              the specification text, starting with README.md
│   └── grammar.ebnf      the grammar, ISO/IEC 14977 EBNF (normative)
├── CHANGELOG.md          what changed in each version, for implementers
└── LICENSE
```

The specification is in [`spec/`](spec/README.md), from the
[introduction](spec/introduction.md) to the [reference](spec/reference.md).
Where the grammar and the text differ, `spec/grammar.ebnf` wins.

## License

MIT; see [LICENSE](LICENSE).
