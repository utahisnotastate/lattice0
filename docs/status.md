# Status and roadmap

## Built and tested

| Component | Language | Tests |
|---|---|---|
| Bump arena + in-place reuse + CRC16 | Rust | 7 |
| Checked alignment | Rust | 3 |
| Pointwise-max merge with lattice-law checks | Rust | 3 |
| JVM opcode effect model + bounds check | Rust | 4 |
| Bounded admission controller | Rust | 3 |
| MCP request firewall | Python | 17 |
| Merkle root + tamper detection | Python | 5 |
| Fleet cost model | Python | 4 |

## Draft, not implemented

- `wit/capability-arena.wit`: WebAssembly Component Model interface for the arena.
- `examples/mcp-client-settings.json`: client config for the planned gateway.

## Roadmap

Roughly in dependency order:

1. **Content-addressed code store** with a dependency DAG resolver.
2. **Class-file reader** so the lifter consumes real `.class` files.
3. **Interval analysis** to derive array-index ranges instead of taking them as input.
4. **MCP gateway server** on `127.0.0.1` using the firewall, with a persisted breaker.
5. **Snapshot verification** of the code store with signed Merkle roots.
6. **Deterministic simulation tests** for merge and admission.
7. **Benchmarks** against JVM baselines, to replace the cost model's assumptions with measurements.

Nothing on this list is claimed to work until it lands here with tests.
