# Contributing

Thanks for your interest. Small, well-tested changes are the easiest to review.

## Setup

See [Getting started](docs/getting-started.md). No dependencies beyond Rust and Python.

## Before opening a pull request

```bash
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test
python3 -m unittest discover -s tests -t . -v
```

CI runs the same commands, plus a bare-metal build of the kernel and Python 3.10, 3.12 and 3.13.

## Ground rules

- **Kernel**: stay `no_std`, no `unsafe`, no panics on caller input, return errors as values. Every new public function gets tests, including edge cases (empty, max values, overflow).
- **Python**: standard library only unless there's a strong reason. Public functions shouldn't raise on malformed input when they sit on a trust boundary.
- **Claims**: don't add numbers to docs that a test or script in this repo can't reproduce. Label assumptions and roadmap items as such.
- **Docs**: if you change behavior, update the matching page in `docs/`.

## Good first issues

- Add property-based tests (e.g. `proptest`) for the merge laws and alignment.
- Add a `Vec`-free CRC32 alongside CRC16.
- Write a minimal HTTP server around `evaluate_firewall` (roadmap item 4).
