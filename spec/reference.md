# Reference

Diagnostics, conformance vectors, examples and known ambiguities for all profiles.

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

An implementation states the spec version and the profiles it implements in its documentation. It MAY also expose them in code, as the spec’s major and minor version and the profile names in the order of the profile table, for example `clogd 0.2 core+fields+patterns+spans`, so a program can report what its logging configuration understands.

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
- Every file in `conformance/vectors/` is a vector file; the schema sits one level up, as `conformance/vectors.schema.json`.

The schema is [`conformance/vectors.schema.json`](../conformance/vectors.schema.json) and the build script [`conformance/build.py`](../conformance/build.py). The packages live in [`packages/`](../packages/), with their manifests at the repository root.

## Examples

### Single-variable configuration in a Kubernetes manifest

Needs Fields and Patterns. A YAML literal block (`|`) keeps the line breaks for readability; sections still end with `;`.

```yaml
env:
  - name: LOG
    value: |
      @audit: info, user|content|system, forms_*|orders=notice;
      @noise: off, not found|access denied, cron|scheduler*;
      *: @noise;
      stderr|sentry: notice, {uid=1}=debug, {roles=admin}=debug;
      sentry: error, runtime!~"^Deprecated"=warning;
      file: off, @audit, runtime=error;
  - name: LOG_STDERR_BUFFER
    value: error
```

Each sink’s directives, joined for reading:

```
stderr  @noise, notice, {uid=1}=debug, {roles=admin}=debug
sentry  @noise, notice, {uid=1}=debug, {roles=admin}=debug, error, runtime!~"^Deprecated"=warning
file    @noise, off, @audit, runtime=error
```

### Per-sink override in a production overlay

Core only. `LOG_SENTRY` replaces the whole `sentry` result from `LOG`; groups defined in `LOG` stay available.

```yaml
  - name: LOG_SENTRY
    value: "error, @noise, runtime=warning"
```

### Separate variables only

Needs Patterns (`LOG_EXCLUDE`).

```bash
LOG_SINKS=stderr,sentry,file
LOG_SINKS_CLI=stderr,sentry
LOG_GROUP_AUDIT='info,user,content,system'
LOG_GROUP_NOISE='off,not found,access denied,cron'
LOG_STDERR='notice,@noise,runtime{request_uri=~"^/admin/(orders|users)/\d+/edit$"}=debug'
LOG_SENTRY='error,runtime|plugin_*=warning,@noise'
LOG_FILE='off,@audit,user{ip!~"^10\."}=notice'
LOG_EXCLUDE='^Deprecated'
```

### Vetoes and switching a sink off

Needs Patterns. Deprecations are vetoed everywhere, `runtime` session warnings stay out of stderr, and Sentry only gets timeouts and deadlocks. An overlay switches the file sink off with one extra variable.

```bash
LOG='@audit: info, user, content, system;
     *:!~"^Deprecated";
     stderr:notice, runtime~"session"=off;
     sentry:error, ~"(?i)timeout|deadlock";
     file:off, @audit'
LOG_FILE=off   # overlay
```

## Known ambiguities

- A directive that should start with a channel named like a level (`error`) needs that channel to have a level (`error=info`) or a default before it (`off, error`).
- Inside quotes, `\"` is a quote and `\\` a backslash. A quoted regex that matches one literal backslash is written `"\\\\"`, or `"\x5c"`.
- In a single-variable configuration only the first top-level `:` separates keys, so `stderr:foo:bar=info` works.
- `|` inside `=~` is regex alternation; elsewhere it separates names or values. `|` in names is never a regex.
- `~` at the start of an item is a pattern item for the whole sink; directly after a target it narrows that directive. `user, ~x` and `user~x` mean different things.
- Includes are OR’d across directives: with `*: ~"a"; stderr: ~"b"`, `stderr` passes records that match `a` or `b`.
- A bare pattern ends at `=`, so `user~a=b=warning` is not one pattern; quote it.
- The `/regex` suffix runs to the end of the directive and is taken literally: it cannot contain `;` in a single-variable configuration, and a second `/` belongs to the regex.
- `{…}` tests only the record and `[{…}]` only spans, so a pasted `RUST_LOG` value behaves exactly as in Rust.
- `my_crate[request]` is a span filter, as in `RUST_LOG`, not a glob.
- Names from code (channels, spans, fields) are not Unicode-normalised: `é` as one code point and `e` followed by a combining accent are different names.
- Unlike PromQL, LogQL and Elasticsearch `NOT`, `!=` and `!~` do not match records that lack the field. Use `?f!=x` for their behaviour.
- Custom level names only work in implementations that declare them; the same directive is invalid elsewhere (`E_UNKNOWN_LEVEL`).
- The same value can mean less in an implementation with fewer profiles: field blocks, patterns and span blocks are dropped with `E_UNSUPPORTED`. By default that refuses the configuration; in Block mode, a sink that relies on a veto, pattern item or include or exclude variable it cannot honour is not built.

## Proposals

Proposals for later versions are tracked as issues with the [`enhancement` label](https://github.com/clogd/clogd-spec/issues?q=label%3Aenhancement) in clogd-spec.
