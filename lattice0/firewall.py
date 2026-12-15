"""Request firewall for a JSON-RPC 2.0 MCP endpoint.

This is a pure function: it takes a parsed request and returns an HTTP status
and a reason. There is no server in this repository yet (see the roadmap in
README.md); the function is meant to sit in front of one.

Checks run in this order:

1. bearer token (constant-time compare)
2. circuit breaker
3. ``X-MCP-Method`` header must equal the body's ``method``
4. no string in ``params`` may mention a protected scope (whole-word match)
5. ``tools/call`` may only name a tool on the allowlist
"""

from __future__ import annotations

import hmac
import re
from typing import Any, Iterable, Iterator, Mapping

PROTECTED_SCOPES: tuple[str, ...] = (
    "utahml",
    "m5-utah",
    "utahprotocol",
    "natura",
    "chronicles of 23",
)

ALLOWED_TOOLS: frozenset[str] = frozenset(
    {
        "lattice_resolve_dag",
        "lattice_lift_bytecode",
        "lattice_smt_discharge",
        "lattice_diff_oracle",
        "lattice_verify_snapshot",
        "lattice_calm_check",
        "lattice_dst_sim",
        "lattice_cegis_verify",
        "lattice_telemetry_sla",
    }
)

# Bounds on how much of a request the scope scan will walk.
MAX_DEPTH = 32
MAX_STRINGS = 10_000


def _compile_scope_pattern(scopes: Iterable[str]) -> re.Pattern[str]:
    """One regex that matches any scope as a whole word or phrase.

    Words are delimited by anything that is not a letter or digit, so
    ``natura`` matches ``natura``, ``Natura/core`` and ``natura_v2`` but not
    ``natural`` or ``supernatural``. Spaces inside a scope match any run of
    whitespace, ``_`` or ``-``.
    """
    parts = []
    for scope in scopes:
        words = [re.escape(w) for w in scope.lower().split()]
        parts.append(r"[\s_\-]+".join(words))
    alternation = "|".join(sorted(parts, key=len, reverse=True))
    return re.compile(rf"(?<![^\W_])(?:{alternation})(?![^\W_])", re.IGNORECASE)


_SCOPE_RE = _compile_scope_pattern(PROTECTED_SCOPES)


class _ScanLimit(Exception):
    pass


def _iter_strings(value: Any, depth: int = 0) -> Iterator[str]:
    """Yields every key and string value in a JSON-like structure."""
    if depth > MAX_DEPTH:
        raise _ScanLimit
    if isinstance(value, str):
        yield value
    elif isinstance(value, Mapping):
        for k, v in value.items():
            yield str(k)
            yield from _iter_strings(v, depth + 1)
    elif isinstance(value, (list, tuple)):
        for v in value:
            yield from _iter_strings(v, depth + 1)
    elif value is not None and not isinstance(value, (bool, int, float)):
        yield str(value)


def mentions_protected_scope(params: Any) -> bool:
    """True if any key or string value in ``params`` names a protected scope.

    Fails closed: structures that are too deep or too large count as a match.
    """
    try:
        for i, s in enumerate(_iter_strings(params)):
            if i >= MAX_STRINGS:
                return True
            if _SCOPE_RE.search(s):
                return True
    except (_ScanLimit, RecursionError):
        return True
    return False


def _ct_equal(a: str, b: str) -> bool:
    """Constant-time string compare that accepts any Unicode input."""
    return hmac.compare_digest(a.encode("utf-8"), b.encode("utf-8"))


def evaluate_firewall(
    token: str,
    auth_hdr: str,
    method_hdr: str,
    body: Any,
    breaker_tripped: bool | int,
) -> tuple[int, str]:
    """Returns ``(http_status, reason)`` for one request. Never raises."""
    if not token or not isinstance(auth_hdr, str) or not _ct_equal(auth_hdr, f"Bearer {token}"):
        return 401, "UNAUTHORIZED"
    if breaker_tripped:
        return 503, "BREAKER_OPEN"
    if not isinstance(body, Mapping):
        return 400, "MALFORMED_REQUEST"
    method = body.get("method")
    if not isinstance(method, str) or not isinstance(method_hdr, str):
        return 400, "MALFORMED_REQUEST"
    if not _ct_equal(method_hdr, method):
        return 400, "METHOD_MISMATCH"
    raw_params = body.get("params", {})
    if raw_params is None:
        raw_params = {}
    if not isinstance(raw_params, (Mapping, list)):
        return 400, "MALFORMED_REQUEST"
    params = dict(raw_params) if isinstance(raw_params, Mapping) else list(raw_params)
    if isinstance(params, dict):
        params.pop("_meta", None)
    if mentions_protected_scope(params):
        return 403, "SOVEREIGN_SCOPE_DENIED"
    if method == "tools/call":
        name = params.get("name") if isinstance(params, dict) else None
        if not isinstance(name, str) or name not in ALLOWED_TOOLS:
            return 403, "TOOL_NOT_IN_ALLOWLIST"
    return 200, "DISPATCHED"
