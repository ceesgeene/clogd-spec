# Reference

Diagnostics and conformance vectors.

## Diagnostics

Diagnostics carry a stable code, the variable and the offending text. Messages are implementation-defined; codes are normative.

| Code | Raised when | Effect |
| --- | --- | --- |
| `E_UNKNOWN_LEVEL` | A bare lead word, the level after `=`, or `LOG_LEVEL` is not a known level name | Item or variable dropped |
| `E_INVALID_ITEM` | An empty target | Item dropped |
| `E_INVALID_NAME` | A sink or level name is not ASCII letters and digits, starting with a letter, with single - or \_ between them | Sink skipped |
| `W_UNKNOWN_SINK` | An active sink isn’t provided by the implementation | Sink skipped |

## Conformance

An implementation conforms when it passes the shared test vectors for the spec version it declares. Vectors are written in YAML and published as JSON (see Files, JSON and the schema); each gives a profile (`core`), an environment, a sink, records and the expected outcome.

The vectors are in [`conformance/vectors/`](../conformance/vectors/), one YAML file per profile with the built JSON next to it. A vector looks like this:

```yaml
- name: LOG_LEVEL is the base of every sink
  profile: core
  env:
    LOG_LEVEL: "error"
    LOG_SINKS: "stderr,file"
    LOG_FILE: "debug"
  sink: stderr
  diagnostics: []
  cases:
    - { channel: x, level: warning, expect: false }
    - { channel: x, level: error,   expect: true }
```

Every vector sets `profile` (`core` for now). A vector MAY list `sinks` to check the active set, `diagnostics` to check what is reported, `effective` to check a sink’s directives, and give `cases`: records with a `channel` and a `level`, and whether they pass (`expect`).

### Files, JSON and the schema

The vectors live in the spec’s own repository, `clogd/clogd-spec`, and are published with each spec version. A runner reads a checkout of the repository. The vectors are written in YAML, one file per profile, and published as JSON. People edit the YAML, which keeps directives readable and allows comments. Runners read only the JSON, which every language parses the same way without a YAML library.

The [README](../README.md#this-repository) shows the repository layout.

- YAML 1.1 parsers read a bare `off`, `on`, `yes` or `no` as a boolean, so the lint rejects a boolean anywhere but `expect`: quote such values.
- `conformance/build.py` writes the JSON; `conformance/build.py --check` fails in CI when a JSON file is missing or differs from its YAML, when the lint finds a boolean, or when a vector breaks the schema.
- The schema rejects unknown keys, so a typo such as `expects:` fails instead of being ignored.
- Every file in `conformance/vectors/` is a vector file; the schema sits one level up, as `conformance/schema.json`.

The schema is [`conformance/schema.json`](../conformance/schema.json) and the build script [`conformance/build.py`](../conformance/build.py).
     *:!~"^Deprecated";
