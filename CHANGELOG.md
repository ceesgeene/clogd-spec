# Changelog

What changed in the specification, the grammar and the conformance vectors, written for
implementers: each entry says what an implementation has to do.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Versions follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html); before 1.0.0 a minor version may
change the meaning of a value.

## [Unreleased]

## [0.2.1] - 2026-12-31

No change to the specification or the vectors.

### Changed

- The Java package is published to Maven Central as `io.github.clogd:clogd-spec`, with sources,
  Javadoc and signatures, instead of being built by JitPack.

## [0.2.0] - 2026-12-30

### Added

- Conformance profiles. Core is required; the extended profiles Fields, Patterns and Spans are
  optional, and conformance is per profile. Every implementation parses the full grammar and
  reports what needs a profile it lacks as `E_UNSUPPORTED`; in Block mode a sink that would
  lose a veto, pattern item or include or exclude variable is not built. Vectors may set
  `implements`, and vectors of a profile live in their own file.
- Fields: field blocks after a target (`app{uid=1}=debug`) and in vetoes (`!{type=x}`), with
  presence, values and globs, numeric ranges and order, regexes and `?` for a missing field.
  `E_INVALID_FIELD_BLOCK` and `E_INVALID_FIELD_FILTER`. Records in vectors may give `message`
  and `fields`.
- Regexes use the RE2-compatible subset by default, else `E_INVALID_REGEX`. A native dialect,
  set in code, MAY be offered; the opt-in lint then reports `W_NONPORTABLE_REGEX`. Vectors may
  set `regex: native`.
- Rule selection: a rule with conditions beats any rule without, and more filters beat fewer,
  before the later rule wins.
- Patterns on the record's template: pattern items `~P` and `!~P`, directive patterns
  `T~P=level`, Rust's `/regex` suffix, and the include and exclude variables
  `LOG_[<SINK>_]INCLUDE[_<NAME>]` and `LOG_[<SINK>_]EXCLUDE[_<NAME>]`, the only variables found
  by prefix. `include` and `exclude` are reserved sink names. Records in vectors may give
  `template`.
- Spans: span blocks `[name]`, `[name{…}]` and `[{…}]` after a target and in vetoes, tested
  against the spans around a record, innermost first. Records in vectors may give `spans`.
- The packages publish the fields, patterns and spans vectors.
- Implementations state the spec version and profiles they implement, and MAY expose them in
  code (`clogd 0.2 core+fields+patterns+spans`).
- The Python package ships `py.typed`, so type checkers use its annotations.

### Changed

- The schema is now `conformance/vectors.schema.json`, and its `$id` follows the repository
  layout: `https://clogd.github.io/spec/0.2/conformance/vectors.schema.json`. The packages'
  `schema()` is unchanged; the file inside them moves with it.

## [0.1.0] - 2026-12-24

### Added

- `LOG_SINKS` selects the active sinks; `LOG_<SINK>` gives a sink its level and `LOG_LEVEL`
  the level of every sink without one. Levels are OpenTelemetry severity numbers; a record
  outside 1–24 counts as the nearest end of the scale.
  Diagnostics `E_UNKNOWN_LEVEL`, `E_INVALID_NAME` and `W_UNKNOWN_SINK`.
- Conformance vectors in `conformance/vectors/`, written in YAML and built to JSON, with
  a JSON Schema. An implementation conforms when it passes every vector.
- Directives: a sink's value is a lead level followed by `channel=level` rules.
  `E_INVALID_ITEM` for an empty target. Vectors may check a sink's `effective` directives.
- Channels: loggers without them expose an attribute or a default channel, both set in code;
  a record without a channel has the default channel, or the empty channel.
- Two checks: `mayAllow(channel, level)` as early as the logger allows, `allows(record)` after;
  `mayAllow` never refuses what `allows` could pass.
- Channel globs (`*`, `?`) and rule selection: an exact channel wins, then the glob with the
  longest literal prefix, then the most literal characters, then the last rule. The empty channel is matched by `*`, never by a name.
- Errors refuse the configuration by default (Throw). Implementations may offer Drop instead,
  chosen in code or deployment configuration. Vectors may set `on_error`.
- Named groups: `LOG_GROUP_<NAME>` defines a group, `@name` uses it.
  `E_UNKNOWN_GROUP` and `E_RECURSIVE_GROUP`.
- Multiple names: `a|b=level` is one rule for both. `E_EMPTY_NAME`.
- Single-variable configuration: `LOG` holds sections separated by `;`, each `key: directives`, where
  the key names sinks or groups (`@name`). `E_SECTION_NO_KEY`, `E_SECTION_EMPTY_KEY` and
  `E_SECTION_MIXED_KEYS`.
- Contexts: an optional identifier for how the process runs (`web`, `cli`, …), set by the
  integration or `LOG_CONTEXT`. `LOG_SINKS_<CONTEXT>` sets the active sinks in that
  context. Vectors may set `context`.
- Level ranges `min..max`, in a lead and after `=`. `E_INVALID_LEVEL_RANGE`.
- Lexical rules and layout: quoted channel names, comment lines, line breaks as whitespace.
  `E_UNBALANCED` and `E_MISSING_SEPARATOR`.
- Channel vetoes `!name`: a vetoed channel never reaches the sink, whatever the rules say.
  `E_VETO_IN_GROUP`; a veto with a level is `E_INVALID_ITEM`.
- The Block mode: like Drop, but a sink that would lose a veto is not built.
- An optional channel hierarchy separator, set in code: `app` then also covers `app.db`.
  Vectors may set `separator`.
  Ancestors and globs rank by their literal prefix; globs never follow the
  hierarchy; quoted names do. An adapter may map its logger's separator to another one.
- Sink options, discovery of the variables under the prefix and an opt-in lint. Options can
  be declared secret: their values never appear in diagnostics.
  A family of sinks, such as `file_*`, lets the environment add sinks of one kind.
  `E_RESERVED_SINK` and `W_UNKNOWN_VARIABLE`.
- Configuration exports: effective, expanded and compact. A runner checks that every
  configuration export loads back to the same configuration. Exports can mask secret options.
- The vectors, the schema and the grammar are published as packages with one API: `clogd/spec` on Packagist, `@clogd/spec` on npm, the `clogd-spec` crate, the `clogd-spec` Python package, the Go module `github.com/clogd/clogd-spec` and the Java artifact `io.github.clogd:clogd-spec`.

[Unreleased]: https://github.com/clogd/clogd-spec/compare/v0.2.1...HEAD
[0.2.1]: https://github.com/clogd/clogd-spec/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/clogd/clogd-spec/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/clogd/clogd-spec/releases/tag/v0.1.0
