# Security model

What the current code protects against, and what it doesn't. Please report vulnerabilities privately (GitHub Security tab, "Report a vulnerability", when enabled) rather than in a public issue.

## Kernel (Rust)

| Property | How |
|---|---|
| No memory-unsafety in this crate | `unsafe_code = "forbid"` at crate level |
| No panics on caller input | all indexing is preceded by bounds checks; arithmetic on caller values uses `checked_*`/`saturating_*`; errors are returned as values |
| No heap | `#![no_std]`, no `alloc`; CI builds for a bare-metal target |
| Reflection can't be admitted | `lifter` and `cegis` reject `REFLECT_UNSAFE` regardless of the allow mask |
| Runaway repair loops stop | `cegis` trips permanently after `R_MAX` attempts |

**Not provided:** CRC16 is an integrity check against accidental corruption, not tamper resistance. Arena handles are offsets, not capabilities: code holding the arena can read any live range.

## Firewall (Python)

| Threat | Mitigation |
|---|---|
| Token guessing by timing | `hmac.compare_digest` on UTF-8 bytes |
| Crashing the gate with odd input (non-ASCII headers, non-dict bodies, non-string names) | type checks; the function never raises (covered by tests) |
| Header/body method confusion | header must equal body `method` |
| Calls to unlisted tools | `tools/call` requires `name` in `ALLOWED_TOOLS` |
| Requests touching protected projects | whole-word scope scan over all keys and string values |
| Resource exhaustion via deeply nested params | depth and string-count limits, fail closed |
| Server overload or incident | breaker flag returns 503 before the body is inspected |

**Not provided:** there is no server yet, so TLS, rate limiting, request-size limits and token rotation are the hosting server's job. The scope filter is a policy tripwire, not data-loss prevention: it doesn't decode base64, follow references, or catch paraphrases. `_meta` is excluded from the scan by design (it carries protocol metadata), so don't route user data through it.

## Merkle

SHA-256 with leaf/node domain separation, so a leaf can't be passed off as an inner node, and a key/value separator, so `("ab", "c")` and `("a", "bc")` hash differently. It proves a set of entries matches a root you already trust; it doesn't establish who produced the root. Signing roots is a roadmap item.
