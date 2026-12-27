# Reference

Diagnostics.

## Diagnostics

Diagnostics carry a stable code, the variable and the offending text. Messages are implementation-defined; codes are normative.

| Code | Raised when | Effect |
| --- | --- | --- |
| `E_UNKNOWN_LEVEL` | `LOG_<SINK>` or `LOG_LEVEL` is not a known level name | Variable dropped |
| `E_INVALID_NAME` | A sink or level name is not ASCII letters and digits, starting with a letter, with single - or \_ between them | Sink skipped |
| `W_UNKNOWN_SINK` | An active sink isn’t provided by the implementation | Sink skipped |
     *:!~"^Deprecated";
