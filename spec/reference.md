# Reference

Diagnostics and conformance vectors for all profiles.

## Diagnostics

Diagnostics carry a stable code, the variable and the offending text. Messages are implementation-defined; codes are normative.

### What errors do

A configuration with an error (an `E_` diagnostic, `E_UNSUPPORTED` included) MUST be refused by default: the implementation reports every diagnostic and builds no sink, for example by throwing. Warnings (`W_`) never refuse a configuration. Implementations MAY offer two other modes, chosen in code or deployment configuration and never by a variable under the prefix:

- **Block:** what is invalid is dropped with its diagnostic, but a sink is not built when it would lose a filter that keeps records out: a veto, a pattern item, the `/regex` suffix, or an include or exclude variable. A global include or exclude variable stops every sink. Other errors only drop what they are about.
- **Drop:** what is invalid is dropped with its diagnostic, and every sink is built.

Refusing suits a configuration read at startup: a refused configuration stops a rollout, and running processes keep the configuration they have. Where the configuration is read per request without a health check, Block keeps one typo from failing every request. In every mode, a refused configuration and a sink that is not built MUST be reported somewhere that does not depend on the logging being configured, such as standard error.

| Code | Raised when | Effect |
| --- | --- | --- |
| `E_UNBALANCED` | Brackets or quotes don’t balance | Parse what can be parsed |
| `E_MISSING_SEPARATOR` | A line break inside a name, channel or unquoted value, or a top-level `:` followed by whitespace or the end of an item (usually a missing `;`) | Item dropped |
| `E_UNKNOWN_LEVEL` | A bare lead word, the level after `=`, or `LOG_LEVEL` is not a known level name; also an unknown name in a level range | Item or variable dropped |
| `E_INVALID_LEVEL_RANGE` | A level range `min..max` has an empty end, `off`, or a max below its min | Item dropped |
| `E_INVALID_ITEM` | An empty target, a veto or pattern item with a level, or a channel name that is quoted only in part or empty (`x"a"`, `""`) | Item dropped |
| `E_EMPTY_NAME` | An empty name between `\|` | Name dropped |
| `E_UNKNOWN_GROUP` | `@name` has no definition | Reference dropped |
| `E_RECURSIVE_GROUP` | A group contains itself, directly or indirectly | Reference dropped |
| `E_VETO_IN_GROUP` | A group definition contains a full veto (pattern items are allowed) | Item dropped |
| `E_INVALID_FIELD_BLOCK` | A block is out of place or malformed: not `name[span]{fields}` in that order, empty, `|` between blocks (`{a=1}\|{b=2}`, `[a\|b]`), or a span block that holds a field filter instead of a span name (`[foo=bar]`: write `{foo=bar}`) | Item dropped |
| `E_INVALID_FIELD_FILTER` | Malformed filter, `?f` without comparison, `!?f`, `!f=x`, a comparison with a value that is not a number (`status>=high`) | Item dropped |
| `E_INVALID_REGEX` | Pattern doesn’t compile, or leaves the RE2-compatible subset (default dialect only) | Item dropped; pattern variable ignored |
| `E_UNSUPPORTED` | An item, block or variable needs a profile the implementation does not implement (a field block without Fields, a pattern without Patterns, a span block without Spans) | Item or variable dropped; when it is a veto, a pattern item or an include or exclude variable, the sink is not built |
| `E_SECTION_NO_KEY` | A `LOG` section has no `:` | Section dropped |
| `E_SECTION_EMPTY_KEY` | An empty key in a section | Section dropped |
| `E_SECTION_MIXED_KEYS` | A section mixes sink and group keys | Section dropped |
| `E_RESERVED_SINK` | A sink is named `sinks`, `context`, `level`, `group`, `include`, `exclude` or `clogd`, or its name starts with `include_` or `exclude_` | Sink skipped |
| `E_INVALID_NAME` | A sink, group, context or level name is not ASCII letters and digits, starting with a letter, with single - or \_ between them | Sink or section skipped; group reference dropped; no context |
| `W_UNKNOWN_SINK` | An active sink isn’t provided by the implementation | Sink skipped |
| `W_UNKNOWN_VARIABLE` | Opt-in lint only: a variable under the prefix that nothing reads | Reported by the lint; never during normal configuration |
| `W_NONPORTABLE_REGEX` | Opt-in lint only, in the native dialect: a pattern outside the RE2-compatible subset | Reported by the lint; never during normal configuration |

## Conformance

An implementation conforms to a profile when it passes the shared test vectors of that profile and of the profiles it requires, for the spec version it declares. Vectors are written in YAML and published as JSON (see Files, JSON and the schema); each gives a profile, an environment, a sink, records and the expected outcome. A runner skips vectors whose profile the implementation does not declare, and runs the vectors that set `implements` only against implementations that declare exactly those profiles.

The vectors are in [`conformance/vectors/`](../conformance/vectors/), one YAML file per profile with the built JSON next to it. A vector looks like this:

```yaml
- name: group levels with post-filter
  profile: core
  env:
    LOG_SINKS: "file"
    LOG_GROUP_AUDIT: "info, user, content=notice"
    LOG_FILE: "off, @audit, content=off"
  sink: file
  cases:
    - { channel: user,    level: info,      expect: true }
    - { channel: content, level: emergency, expect: false }
    - { channel: runtime, level: error,     expect: false }
```

Every vector sets `profile` (`core`, `fields`, `patterns` or `spans`). A vector MAY also set `implements` (the exact profiles the implementation must declare; for testing `E_UNSUPPORTED`), `context` (no context when absent) and `separator` (flat channels when absent), `on_error` (`throw`, `block` or `drop`; `throw` when absent, so a vector with an error and no `on_error` expects the configuration to be refused, with exactly its diagnostics), list `sinks` to check the active set, `diagnostics` to check what is reported, `effective` to check a sink’s directives, and give `cases`: records with a `channel` and a `level`, and whether they pass (`expect`). A record MAY also give a `message`, a `template`, `fields` and `spans` (innermost first, each a `name` with optional `fields`).

A runner also checks, for every vector, that loading each configuration export (`effective`, `expanded` and `compact`, see From a map, and back) again with the same settings gives the same active sinks, the same directives per sink and per group, and the same diagnostics. `expanded` and `compact` are written from what was parsed, so a `LOG` section without a usable key (`E_SECTION_*`) and an invalid `LOG_LEVEL` leave nothing behind there; those diagnostics are left out of the comparison for those two configuration exports. For a refused configuration, the configuration exports are made from the same variables loaded with `drop`, and each must be refused with the same diagnostics, apart from those left out.

### Files, JSON and the schema

The vectors live in the spec’s own repository, `clogd/clogd-spec`, and are published with each spec version as packages that hold only the JSON files, the schema and the grammar: `clogd/spec` on Packagist, `@clogd/spec` on npm, the `clogd-spec` crate, the `clogd-spec` Python package, the Go module `github.com/clogd/clogd-spec` and the Java artifact `io.github.clogd:clogd-spec`. Each has the same API: the list of vector files, the vector files as JSON text in name order, the schema and the grammar. A runner pins one of them, or reads a checkout of the repository. The vectors are written in YAML, one file per profile, and published as JSON. People edit the YAML, which keeps directives readable and allows comments. Runners read only the JSON, which every language parses the same way without a YAML library.

The [README](../README.md#this-repository) shows the repository layout.

- YAML 1.1 parsers read a bare `off`, `on`, `yes` or `no` as a boolean, so the lint rejects a boolean anywhere but `expect` and record `fields`: quote such values.
- `conformance/build.py` writes the JSON; `conformance/build.py --check` fails in CI when a JSON file is missing or differs from its YAML, when the lint finds a boolean, or when a vector breaks the schema.
- The schema rejects unknown keys, so a typo such as `expects:` fails instead of being ignored.
- Every file in `conformance/vectors/` is a vector file; the schema sits one level up, as `conformance/schema.json`.

The schema is [`conformance/schema.json`](../conformance/schema.json) and the build script [`conformance/build.py`](../conformance/build.py). The packages live in [`packages/`](../packages/), with their manifests at the repository root.
