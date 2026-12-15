"""A guided tour of the Python modules. Run from the repo root with:

    python3 examples/python_tour.py
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

from lattice0.firewall import evaluate_firewall  # noqa: E402
from lattice0.merkle import merkle_root, verify  # noqa: E402
from lattice0.tco import Assumptions, compute_fleet_tco  # noqa: E402

# 1. Firewall
token = "demo-token"
req = {"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "lattice_resolve_dag", "q": "natural language"}}
print("allowed request:   ", evaluate_firewall(token, f"Bearer {token}", "tools/call", req, breaker_tripped=False))
req["params"]["repo"] = "natura"
print("protected scope:   ", evaluate_firewall(token, f"Bearer {token}", "tools/call", req, breaker_tripped=False))
print("wrong token:       ", evaluate_firewall(token, "Bearer nope", "tools/call", req, breaker_tripped=False))

# 2. Merkle tamper check
files = {"a.txt": b"alpha", "b.txt": b"beta", "c.txt": b"gamma"}
root = merkle_root(files)
print("merkle root:       ", root[:16], "...")
files["b.txt"] = b"Beta"
print("still verifies?    ", verify(files, root))

# 3. Cost model with your own assumptions
s = compute_fleet_tco(Assumptions(n_services=50, migration_hrs_per_service=120))
print("50 services, 120h migration each -> payback", s.payback_months, "months (assumed inputs)")
