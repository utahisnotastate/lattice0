# Getting started

About five minutes. You need **Rust** (1.70 or newer) and **Python** (3.10 or newer). Nothing else: no packages to install.

## 1. Install the tools

**macOS / Linux**

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh   # Rust
python3 --version                                                  # Python is usually already there
```

**Windows**: install Rust from <https://rustup.rs> and Python from <https://www.python.org/downloads/>. In the commands below, use `python` instead of `python3`.

## 2. Get the code

```bash
git clone https://github.com/utahisnotastate/lattice0
cd lattice0
```

## 3. Run the tests

```bash
cargo test                                         # 20 Rust tests
python3 -m unittest discover -s tests -t . -v      # 26 Python tests
```

## 4. Take the tours

```bash
cargo run -p lattice0-kernel --example tour
python3 examples/python_tour.py
```

The Rust tour should print something like:

```text
arena holds "HELLO", 59 bytes left
after reset: 64 bytes left
crc16("payload") = 0x6f6e, verify ok = true
align 13 up to 8 -> Ok(16)
align with 12   -> Err(NotPowerOfTwo { align: 12 })
merged counters = [3, 5, 7]
file-reading method, FS allowed  -> Ok(2)
file-reading method, pure only   -> Err(UnauthorizedEffect { mask: 2, unauthorized: 2 })
candidate -> Ok(NeedsRepair { attempt: 1, reason: G1CapabilityDenied { unauthorized_bits: 1 } })
candidate -> Ok(NeedsRepair { attempt: 2, reason: G2SmtBoundsFailed })
candidate -> Ok(Admitted { attempt: 3 })
```

And the Python tour:

```text
allowed request:    (200, 'DISPATCHED')
protected scope:    (403, 'SOVEREIGN_SCOPE_DENIED')
wrong token:        (401, 'UNAUTHORIZED')
merkle root:        856abaa267e21d9f ...
still verifies?     False
50 services, 120h migration each -> payback 28.2 months (assumed inputs)
```

## 5. Try the cost model with your own numbers

```bash
python3 -m lattice0.tco --help
python3 -m lattice0.tco --services 200 --replicas 3 --eng-hr-usd 95 --migration-hrs 80
```

## Troubleshooting

| Symptom | Fix |
|---|---|
| `cargo: command not found` | Open a new terminal after installing Rust, or run `source ~/.cargo/env`. |
| `ModuleNotFoundError: lattice0` | Run Python commands from the repository root. |
| `SyntaxError` on `X \| None` | Your Python is older than 3.10. |
| Want to check the kernel really has no `std` | `rustup target add thumbv7em-none-eabihf && cargo build -p lattice0-kernel --target thumbv7em-none-eabihf` |
