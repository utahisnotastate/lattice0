# Python guide

Standard library only, Python 3.10+. Import from the repository root (`import lattice0`). A runnable walkthrough is in [`examples/python_tour.py`](../examples/python_tour.py).

## Firewall

```python
from lattice0.firewall import evaluate_firewall

status, reason = evaluate_firewall(
    token="server-secret",
    auth_hdr=request.headers["Authorization"],
    method_hdr=request.headers["X-MCP-Method"],
    body=request.json(),
    breaker_tripped=False,
)
```

It never raises. Results, in the order they are checked:

| Status | Reason | When |
|---|---|---|
| 401 | `UNAUTHORIZED` | empty server token, or header isn't exactly `Bearer <token>` (constant-time compare) |
| 503 | `BREAKER_OPEN` | `breaker_tripped` is truthy |
| 400 | `MALFORMED_REQUEST` | body isn't an object, `method` isn't a string, or `params` isn't an object/array/null |
| 400 | `METHOD_MISMATCH` | header method differs from body method |
| 403 | `SOVEREIGN_SCOPE_DENIED` | any key or string in `params` (except `_meta`) names a protected scope |
| 403 | `TOOL_NOT_IN_ALLOWLIST` | `tools/call` with a `name` not in `ALLOWED_TOOLS` |
| 200 | `DISPATCHED` | passed |

**Protected-scope matching** is whole-word and case-insensitive. `natura` matches `natura`, `Natura/core` and `natura_v2`, but not `natural`. Multi-word scopes like `chronicles of 23` match across spaces, `_` or `-`. To change the list, edit `PROTECTED_SCOPES`; the regex is rebuilt at import. Inputs nested deeper than `MAX_DEPTH` or with more than `MAX_STRINGS` strings are treated as matches (fail closed).

`mentions_protected_scope(params)` is exposed separately if you want the scope check alone.

## Merkle

```python
from lattice0.merkle import merkle_root, verify

root = merkle_root({"a.txt": b"alpha", "b.txt": b"beta"})
verify({"a.txt": b"alpha", "b.txt": b"beta"}, root)    # True
verify({"a.txt": b"alpha", "b.txt": b"Beta"}, root)    # False
```

Leaves are sorted by key, so insertion order does not matter. Leaves hash as `sha256(0x00 || key || 0x1f || value)` and inner nodes as `sha256(0x01 || left || right)`; odd levels duplicate the last node. The empty map hashes to `sha256(b"")`.

## Cost model

See [Cost model](cost-model.md).

## Running the tests

```bash
python3 -m unittest discover -s tests -t . -v
```
