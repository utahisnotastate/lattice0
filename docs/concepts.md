# Concepts

For readers comfortable with programming-language and systems ideas. Each section says what the idea is, why Lattice 0 wants it, and how much of it exists in this repo.

## Content addressing

A definition's identity is a hash of its normalized contents. Dependencies are then edges to hashes, not to `name@version` strings, which removes version-range resolution, makes builds reproducible by construction, and makes "is this the code I reviewed?" a hash comparison.

*In this repo:* `lattice0.merkle` computes roots over keyed content with leaf/node domain separation, the building block for verifying a snapshot of a code store. The store and DAG resolver are on the roadmap.

## Effect types as capabilities

Each function carries a set of effects it may perform. Lattice 0 encodes this as a `u64` bitmask (`effects.rs`): `NET_TLS`, `FS_READ`, `MEM_MUTATE`, `REFLECT_UNSAFE`. A caller grants an *allow mask*; anything outside it is rejected. Because the mask is just bits, checking is `effects & !allow == 0`, constant time.

`REFLECT_UNSAFE` is special: it is never admitted, even if the allow mask includes it, because reflection that bypasses access checks makes every other effect claim unverifiable.

*In this repo:* `lifter` infers masks over a 9-opcode JVM model; `cegis` enforces them as its first gate.

## Lifting legacy bytecode

A migration path needs to ingest existing JVM code. The lifter walks opcodes, ORs in the effect of each one, refuses reflection, and requires every array access to carry an index interval provably inside the array (`0 ≤ lo ≤ hi < len`).

*In this repo:* a model only. Opcodes are supplied pre-decoded and index intervals are supplied by the caller. Parsing `.class` files and deriving intervals by abstract interpretation are roadmap items.

## Arenas and "functional but in place"

Allocation is a pointer bump; freeing a scope resets the pointer, O(1). When a value is uniquely owned, an update can overwrite it in place instead of allocating a copy ("functional but in place", the idea behind Perceus-style reference counting). `fbip_reuse` models that with a same-size overwrite.

*In this repo:* `arena.rs`, fixed capacity, no heap, no `unsafe`, all bounds checked.

## Join-semilattice merge

If replica state only ever moves "up" a lattice and merging is the lattice join, replicas converge regardless of message order or duplication (the CALM theorem's coordination-free case). Pointwise `max` over counters is the simplest such join.

*In this repo:* `consensus::calm_lattice_join`, with tests that check commutativity, associativity and idempotence on samples.

## Bounded counterexample-guided admission

Code proposed by a person or an AI agent passes ordered gates: reflection, capabilities, bounds, then a differential test against a reference. A failure returns a reason so the proposer can repair and retry, and a hard retry budget trips a breaker so a stuck loop cannot spin forever.

*In this repo:* `cegis.rs`. The gates take their verdicts as inputs; wiring them to a real SMT solver and differential oracle is roadmap work.

## Request firewall for AI tooling

When tools are exposed to AI agents over the Model Context Protocol (MCP), the server needs a cheap, deterministic gate in front of every call: authentication, a breaker, method consistency, protected scopes and a tool allowlist.

*In this repo:* `lattice0.firewall`. See the [security model](security.md).
