# Core

This chapter defines the variables, the grammar, how values resolve, and what levels mean. The Introduction chapter has the overview and the conventions.

## Variables

All variables share a prefix. The default prefix is `LOG_`; implementations MAY make it configurable.

| Variable | Format | Example |
| --- | --- | --- |
| `LOG_SINKS` | Comma-separated active sinks | `stderr,file,sentry` |
| `LOG_LEVEL` | Base level for every sink; a single level name | `warning` |
| `LOG_<SINK>` | Level for one sink. `off` switches the sink off entirely | `LOG_STDERR=info`, `LOG_SENTRY=off` |

Sinks are identifiers. Which sinks exist and what they do is implementation-defined. `<SINK>` maps to variable names as described under Lexical rules.

## Grammar

The grammar is maintained in [grammar.ebnf](grammar.ebnf), in ISO/IEC 14977 EBNF. The table below explains it; where they differ, the grammar wins.

### Lexical rules

| Item | Rule |
| --- | --- |
| Encoding | UTF-8; matching works on Unicode code points |
| Sink and level names | ASCII: letters and digits, starting with a letter, with single `-` or `_` between them (not at the end, never two in a row); otherwise `E_INVALID_NAME`. Compared case-insensitively, with `-` and `_` the same: `my-sink`, `my_sink` and `MY-SINK` are one sink |
| Variable names | Compared in uppercase. `<SINK>` in upper snake case: letters uppercased, `-` becomes `_` (`my-sink` → `LOG_MY_SINK`) |
| Empty variables | An empty value counts as unset |

## Resolution

Each source replaces the previous one; nothing merges across sources.

**A sink’s level**, in order:

1. The base: `LOG_LEVEL`, else `warning`.
2. `LOG_<SINK>` when set.

`LOG_LEVEL` holds exactly one level name, case-insensitive; anything else is `E_UNKNOWN_LEVEL` and the variable is ignored. A sink’s own level overrides the base.

**Active sinks** are determined once, at configuration time:

1. `LOG_SINKS`, when set.
2. Otherwise implementation-defined (RECOMMENDED: `stderr`).

`LOG_SINKS` decides which sinks exist; `LOG_<SINK>` decides how each one filters. A sink whose level is `off` MUST NOT be built: no client, no connection.

An active sink that the implementation does not provide is skipped with `W_UNKNOWN_SINK`. It is a warning, not an error: one environment is often shared by processes that do not all provide the same sinks.

## Semantics

### Levels

Levels are names on the OpenTelemetry SeverityNumber scale (1–24, higher is more severe). A record passes when its severity is at least the threshold. The canonical levels follow the syslog column of OpenTelemetry’s [example severity mappings](https://opentelemetry.io/docs/specs/otel/logs/data-model-appendix/) (Logs Data Model, Appendix B), so `critical` and `alert` sit in the ERROR band and `emergency`, with its alias `fatal`, starts the FATAL band. Adapters map native levels onto the scale. A record severity above 24 counts as 24 and one below 1 as 1, so `off` drops every record and no level falls outside a range by being too severe. Numeric levels are not part of the syntax.

| Canonical name (aliases) | Severity |
| --- | --- |
| `all` | 1 |
| `trace` | 1 |
| `debug` | 5 |
| `info` | 9 |
| `notice` | 10 |
| `warning` (`warn`) | 13 |
| `error` (`err`) | 17 |
| `critical` (`crit`) | 18 |
| `alert` | 19 |
| `emergency` (`emerg`, `fatal`) | 21 |
| `off` (`none`) | above every level |

Implementations MAY declare extra level names with a severity number (Java `fine` = 7, `finest` = 2). They MUST NOT redefine canonical names or aliases. Shared configurations SHOULD use canonical names only.

### Error handling

- Configuration errors MUST NOT stop logging or the application. Implementations fail open per variable.
- Every problem MUST be reported as a diagnostic (see Diagnostics in the Reference chapter). Implementations SHOULD also expose each sink’s level.
