# CLOGD — Compact Log Directives

**Keep your sinks unclogged.**

CLOGD is a framework-agnostic specification for configuring logging through
environment variables: which sinks are active, and per sink a directive that
sets levels per channel, with optional field, message and span filters.

```bash
LOG_SINKS=stderr,sentry
LOG_STDERR='info, app=debug, !~"^Health check"'
LOG_SENTRY='error, !runtime{type=deprecation}'
```

- `LOG_SINKS` turns on two sinks.
- stderr gets `info` and up, `debug` and up for the `app` channel, and never a
  record whose message template starts with "Health check".
- Sentry gets `error` and up, except deprecations from the `runtime` channel.

The same configuration fits in one variable, one section per sink:

```bash
LOG='stderr: info, app=debug, !~"^Health check";
     sentry: error, !runtime{type=deprecation}'
```

Simple values read like Rust's `RUST_LOG` (`info,my_crate=debug`,
`hyper::proto=debug`, the `/regex` suffix and span filters such as
`[request{user=5}]` mean the same). CLOGD adds sinks, level ranges, named
groups, multiple names with `|`, glob channels, field filters with regexes, vetoes and
pattern items. Levels are OpenTelemetry severity numbers.

> **Status:** 0.2.1. The syntax may still change. Read it at
> [clogd.github.io/spec/0.2](https://clogd.github.io/spec/0.2/).

CLOGD is pronounced like "clogged" and written CLOGD, or `clogd` in package
names; in conversation, "log directives" is fine. It is not a daemon, and it is
unrelated to CLEF (Serilog's Compact Log Event Format): CLEF defines what a log
event looks like, CLOGD decides which events reach which sink.

## Profiles

Every implementation implements Core; the extended profiles are optional.
All of them parse the full grammar, so a value never parses differently between
implementations; a missing profile reports `E_UNSUPPORTED`.

| Profile  | Requires | Adds |
| -------- | -------- | ---- |
| Core     | —        | variables, sinks, sections, context, levels and level ranges, channels and globs, groups, rule selection, channel vetoes `!name`, error handling |
| Fields   | Core     | field blocks after a target (`app{uid=1}`), comparisons, `?`, field blocks in vetoes `!{…}` |
| Patterns | Core     | pattern items `~P` and `!~P`, directive patterns, the `/regex` suffix, include and exclude variables |
| Spans    | Fields   | span blocks (`[name]`, `[name{…}]`, `[{…}]`) in rules and vetoes |

## This repository

```
clogd-spec/
├── spec/
│   ├── *.md              the specification text, starting with README.md
│   └── grammar.ebnf      the grammar, ISO/IEC 14977 EBNF (normative)
├── conformance/
│   ├── vectors/
│   │   ├── core.yaml     the conformance vectors, one file per profile
│   │   ├── core.json     built from the YAML; what runners read
│   │   └── …             fields, patterns, spans
│   ├── build.py          YAML → JSON, with a lint and the schema check
│   └── vectors.schema.json  JSON Schema of a vector file
├── packages/             java/, js/, php/, python/, rust/: the language packages
├── composer.json, package.json, Cargo.toml, pyproject.toml
│                         their manifests, which the tools need at the root
├── go.mod, spec.go       the Go module, which embeds from the root
├── CHANGELOG.md          what changed in each version, for implementers
└── LICENSE
```

The specification is in [`spec/`](spec/README.md), from the
[introduction](spec/introduction.md) to the [reference](spec/reference.md).
Where the grammar and the text differ, `spec/grammar.ebnf` wins.

## Conformance vectors

Each vector sets environment variables, then checks the diagnostics, the active
sinks, the effective directives and whether given records pass. An
implementation conforms to a profile when it passes every vector labelled with
that profile and with the profiles it requires. A runner also loads each
configuration export (effective, expanded and compact) and checks that it
gives the same result. `conformance/vectors.schema.json` describes every key; every
file in `conformance/vectors/` is a vector file.

```yaml
- name: level range splits stdout and stderr
  profile: core
  env:
    LOG_SINKS: stdout,stderr
    LOG_STDOUT: info..warning
    LOG_STDERR: error
  sink: stdout
  cases:
  - {channel: app, level: debug,   expect: false}
  - {channel: app, level: info,    expect: true}
  - {channel: app, level: warning, expect: true}
  - {channel: app, level: error,   expect: false}
```

The vectors are published as packages that hold only the built JSON, the schema
and the grammar. Every package has the same API: the list of vector files,
the vector files as JSON text in name order, the schema and the grammar. Pin
one as a dev-dependency and run every vector:

| Language   | Install | Use |
| ---------- | ------- | --- |
| Go         | `go get github.com/clogd/clogd-spec` | `clogdspec.Vectors()` |
| Java       | `io.github.clogd:clogd-spec`, test scope | `ClogdSpec.vectors()` |
| JavaScript | `npm install --save-dev @clogd/spec` | `import { vectors } from '@clogd/spec'` |
| PHP        | `composer require --dev clogd/spec` | `Clogd\Spec::vectors()` |
| Python     | `pip install clogd-spec` | `clogd_spec.vectors()` |
| Rust       | `clogd-spec = "0.2"` under `[dev-dependencies]` | `clogd_spec::vectors()` |

The Java package is on Maven Central from 0.2.1; 0.1.0 and 0.2.0 are only on JitPack, as
`com.github.clogd:clogd-spec`.

```rust
for (file, json) in clogd_spec::vectors() {
    // run every vector in `json`
}
```

## Implementations

The implementations, each with all four profiles:

| Language   | Repository | Packages |
| ---------- | ---------- | -------- |
| Go         | [clogd-go](https://github.com/clogd/clogd-go) | `github.com/clogd/clogd-go`, with `clogdslog` |
| Java       | [clogd-java](https://github.com/clogd/clogd-java) | `io.github.clogd:clogd` |
| JavaScript | [clogd-js](https://github.com/clogd/clogd-js) | `@clogd/core`, `@clogd/extended` |
| PHP        | [clogd-php](https://github.com/clogd/clogd-php) | `clogd/core`, `clogd/extended` |
| Python     | [clogd-python](https://github.com/clogd/clogd-python) | `clogd`, with `clogd.stdlib` |
| Rust       | [clogd-rust](https://github.com/clogd/clogd-rust) | `clogd`, `clogd-log` |

[clogd.github.io](https://clogd.github.io/) lists them as well.

## Contributing

Vectors are written in YAML, because people read and edit them, and published
as JSON, which every language parses the same way.

1. Edit `conformance/vectors/*.yaml`. Quote values such as `off`, `on`, `yes` and `no`:
   YAML would read them as booleans, and the lint refuses that.
2. Run `uv run conformance/build.py` to write the JSON. uv installs PyYAML and
   jsonschema from the script's own header. Without uv, install them with
   `pip install --requirements-from-script conformance/build.py` (pip 26 and later)
   or `pip install pyyaml jsonschema`, then run `python3 conformance/build.py`.
3. Commit the YAML and the JSON together. `conformance/build.py --check` fails when
   a JSON file is missing or out of date, or a vector breaks the schema.
4. Add a line for implementers to `CHANGELOG.md`, under `Unreleased`.

A release sets the same version in `Cargo.toml`, `package.json`,
`pyproject.toml` and `packages/java/pom.xml`, then tags it (`v0.1.0`); Composer and Go
take the version from the tag.
The tag runs the release workflow: once CI passes, it publishes to the registries
that the repository variable `PUBLISH_TO` lists (`npm,crates,pypi,maven`). Packagist and the Go
module proxy pick up the tag themselves. To publish a released version to a registry
later, add it to `PUBLISH_TO` and run the workflow by hand on the version's tag.

## License

MIT; see [LICENSE](LICENSE).
