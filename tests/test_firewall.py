import unittest

from lattice0.firewall import ALLOWED_TOOLS, evaluate_firewall, mentions_protected_scope

TOK = "test_token"
AUTH = f"Bearer {TOK}"
TOOL = "lattice_resolve_dag"


def call(params, method="tools/call", hdr=None, breaker=0, auth=AUTH):
    body = {"jsonrpc": "2.0", "id": 1, "method": method, "params": params}
    return evaluate_firewall(TOK, auth, hdr if hdr is not None else method, body, breaker)


class OriginalMatrix(unittest.TestCase):
    """The six cases from the original CI script still hold."""

    def test_bad_token(self):
        self.assertEqual(call({"name": TOOL}, auth="Bearer bad"), (401, "UNAUTHORIZED"))

    def test_method_mismatch(self):
        self.assertEqual(call({"name": TOOL}, hdr="tools/list"), (400, "METHOD_MISMATCH"))

    def test_protected_scope(self):
        self.assertEqual(call({"name": TOOL, "repo": "utahML"}), (403, "SOVEREIGN_SCOPE_DENIED"))

    def test_unlisted_tool(self):
        self.assertEqual(call({"name": "unlisted_tool"}), (403, "TOOL_NOT_IN_ALLOWLIST"))

    def test_breaker(self):
        self.assertEqual(call({"name": TOOL}, breaker=1), (503, "BREAKER_OPEN"))

    def test_meta_is_ignored(self):
        self.assertEqual(call({"name": TOOL, "_meta": {"repo": "natura"}}), (200, "DISPATCHED"))


class ScopeMatching(unittest.TestCase):
    def test_no_false_positive_on_ordinary_words(self):
        # The old substring check blocked all of these.
        for text in [
            "natural language query",
            "Supernatural season 3",
            "denaturation curve",
            "naturally sorted",
            "chronicles of 230 years",
            "utahmlx",
        ]:
            with self.subTest(text=text):
                self.assertFalse(mentions_protected_scope({"q": text}))
                self.assertEqual(call({"name": TOOL, "q": text}), (200, "DISPATCHED"))

    def test_true_positives(self):
        for text in [
            "natura",
            "NATURA",
            "see natura/core",
            "natura_v2",
            "repo: utahML",
            "m5-utah",
            "UtahProtocol spec",
            "chronicles of 23",
            "Chronicles  of\t23",
            "chronicles_of_23",
        ]:
            with self.subTest(text=text):
                self.assertTrue(mentions_protected_scope({"q": text}))

    def test_scans_keys_and_nested_values(self):
        self.assertTrue(mentions_protected_scope({"natura": 1}))
        self.assertTrue(mentions_protected_scope({"a": [{"b": ["x", "utahml"]}]}))
        self.assertFalse(mentions_protected_scope({"a": [1, 2.5, True, None]}))

    def test_fails_closed_on_deep_nesting(self):
        deep = "ok"
        for _ in range(100):
            deep = [deep]
        self.assertTrue(mentions_protected_scope({"x": deep}))


class Robustness(unittest.TestCase):
    def test_non_ascii_header_does_not_raise(self):
        self.assertEqual(call({"name": TOOL}, auth="Bearer tökén"), (401, "UNAUTHORIZED"))
        self.assertEqual(call({"name": TOOL}, hdr="tööls/call"), (400, "METHOD_MISMATCH"))

    def test_empty_token_rejects_everything(self):
        self.assertEqual(evaluate_firewall("", "Bearer ", "tools/call", {"method": "tools/call"}, 0), (401, "UNAUTHORIZED"))

    def test_malformed_bodies(self):
        self.assertEqual(evaluate_firewall(TOK, AUTH, "x", "not a dict", 0), (400, "MALFORMED_REQUEST"))
        self.assertEqual(evaluate_firewall(TOK, AUTH, "x", {"method": 5}, 0), (400, "MALFORMED_REQUEST"))
        self.assertEqual(call("string params"), (400, "MALFORMED_REQUEST"))

    def test_missing_or_null_params(self):
        self.assertEqual(call(None, method="tools/list"), (200, "DISPATCHED"))
        self.assertEqual(call(None), (403, "TOOL_NOT_IN_ALLOWLIST"))

    def test_non_string_tool_name(self):
        self.assertEqual(call({"name": ["lattice_resolve_dag"]}), (403, "TOOL_NOT_IN_ALLOWLIST"))

    def test_input_not_mutated(self):
        params = {"name": TOOL, "_meta": {"a": 1}}
        call(params)
        self.assertIn("_meta", params)

    def test_every_allowlisted_tool_dispatches(self):
        for tool in ALLOWED_TOOLS:
            self.assertEqual(call({"name": tool}), (200, "DISPATCHED"))


if __name__ == "__main__":
    unittest.main()
