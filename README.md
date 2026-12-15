# Lattice 0

Lattice 0 is a design for a runtime where code is **content-addressed** (identified by the hash of what it is, not a name and a version string), every function carries an **effect type** (network, file system, mutation, reflection), and memory is managed with **scoped arenas** instead of a tracing garbage collector.

This repository is the first, small, working slice of that design: a `no_std` Rust kernel and a few Python components, all tested. The larger system is described in the [roadmap](#roadmap) and is **not built yet**.

**New here?** The [documentation](docs/README.md) has a path for every kind of reader, from [plain English](docs/plain-english.md) to the [kernel API](docs/kernel.md).

## What's here

### `crates/lattice0-kernel` (Rust, `#![no_std]`, no `unsafe`)

| Module | What it does |
|---|---|
| `arena` | Fixed-capacity bump arena. Allocate, read, overwrite a live slice in place with same-size data, free everything at once. Also CRC16-CCITT and a checked verify. |
| `align` | Rounds an offset up to a power-of-two alignment, returning an error instead of wrapping on overflow. |
| `consensus` | Pointwise-max merge of `u64` vectors. Tests check it is commutative, associative and idempotent, so replicas can merge in any order. |
| `effects` | The effect bits: `NET_TLS`, `FS_READ`, `MEM_MUTATE`, `REFLECT_UNSAFE`. |
| `lifter` | A model of effect inference over 9 JVM opcodes. Given decoded opcodes and an allow mask, it computes the method's effects, rejects reflection outright, and rejects array loads whose index range could go out of bounds. It does not parse `.class` files. |
| `cegis` | A bounded admission state machine: a candidate passes four gates in order (reflection, capabilities, bounds, differential test) and may be retried at most `R_MAX` times before the controller trips. |

All errors are returned as values; nothing panics on caller input. CI also builds the crate for a bare-metal target (`thumbv7em-none-eabihf`) to prove it really has no `std` dependency.

### `lattice0/` (Python 3.10+, standard library only)

| Module | What it does |
|---|---|
| `firewall` | Request filter for a JSON-RPC 2.0 MCP endpoint: bearer token (constant-time), circuit breaker, method-header check, protected-scope filter, tool allowlist. Pure function, never raises. |
| `merkle` | SHA-256 Merkle root over key/value entries with leaf/node domain separation; detects single-bit tampering, added and removed entries. |
| `tco` | A 3-year fleet cost model comparing JVM services to a hypothetical Lattice 0 runtime. **Every Lattice 0 input is an assumption**, exposed as a parameter. |

### Other files

- `wit/capability-arena.wit`: a draft WebAssembly Component Model interface for the arena. Not yet implemented by any component.
- `examples/python_tour.py` and `crates/lattice0-kernel/examples/tour.rs`: runnable tours of every module.
- `examples/mcp-client-settings.json`: client config for the planned MCP gateway server (see roadmap). There is no server in this repo yet.

## Quickstart

```bash
# Rust
cargo test
cargo clippy --all-targets -- -D warnings

# Python
python3 -m unittest discover -s tests -t . -v
python3 -m lattice0.tco --services 200 --migration-hrs 80

# Guided tours
cargo run -p lattice0-kernel --example tour
python3 examples/python_tour.py
```

Full walkthrough: [docs/getting-started.md](docs/getting-started.md).

Current status: 20 Rust tests and 26 Python tests pass; clippy is clean with `-D warnings`.

## Design notes

**Scope firewall.** The protected-scope check matches whole words and phrases in every key and string value of `params`, case-insensitively. An earlier version did a substring search over `str(params)`, which blocked any request containing "natural", "supernatural" or "denaturation" because they contain `natura`. Tests now cover both the false positives that used to fire and the true positives that must still fire. Deeply nested or oversized inputs fail closed.

**Cost model.** With the default assumptions the model prints a 3-year difference of about $14.2M for 1,000 services. That number is arithmetic on assumed inputs (e.g. 0.5 vCPU and 0.25 GB per Lattice 0 pod, 40 engineer-hours to migrate each service), not a measurement. Change the inputs and the answer changes; if Lattice 0 costs as much as the JVM to run, the model reports that it never pays back.

## Why not just polish Java? (an opinionated aside)

*This section is the author's opinion.*

In 2026 Netflix previewed `ja` ([coverage](https://runtimewire.com/article/netflix-ja-java-toolchain-coding-agents)), a new Java toolchain built around `module-info.java`. My take: it's a lot of talented engineering time spent putting a fresh coat of paint on a 30-year-old house whose foundations are the real problem. Version strings, a module system that much of the ecosystem never adopted, a garbage-collected heap, and reflection that can walk through any wall: `ja` makes all of that nicer to drive, but it's still the same car. Honestly, I think it's a waste of Netflix's time and resources.

I'd rather spend my own time on changing the foundations. That's what Lattice 0 is, and it's the same instinct behind my other personal projects, like utahflix. They're small and early, but they go after the root of the problem instead of the trim.

Here's the difference in one table:

| Question | Module-centric Java tooling | Lattice 0 design |
|---|---|---|
| What identifies a dependency? | Name + version, resolved from a repository | Hash of the code itself, so the same name can never mean two different things |
| What can a function do? | Anything the JVM permits at runtime; reflection can bypass access checks | Declared in its effect type and checked at admission; reflection is rejected |
| How is memory reclaimed? | Tracing GC | Scoped arenas freed in O(1), in-place reuse when a value is uniquely owned |
| How do tools and agents inspect code? | Parse source and build files | Query a typed, content-addressed graph |

The kernel in this repo implements small pieces of the right-hand column (arenas, effect masks, admission gates). The rest is the roadmap.

## Roadmap

Details in [docs/status.md](docs/status.md).

Planned, not yet built:

- **Content-addressed code store**: hash-identified definitions and a dependency DAG resolver.
- **Bytecode lifter**: read real `.class` files and lift them into effect-typed form, replacing the opcode model in `lifter`.
- **Bounds prover**: derive index intervals from code instead of taking them from the caller.
- **MCP gateway server**: an HTTP server on `127.0.0.1` that uses `firewall` in front of the `lattice_*` tools listed in `examples/mcp-client-settings.json`, with a persisted circuit breaker.
- **Snapshot verification**: Merkle roots over a stored code graph, built on `merkle`.
- **Deterministic simulation testing** for the merge and admission logic.
- **Benchmarks**: measured startup, memory and throughput against JVM baselines, to replace the assumptions in `tco`.

## License

Apache-2.0. See [LICENSE](LICENSE).
