# Glossary

**Admission controller**: the gatekeeper that decides whether proposed code may run. Here: `cegis.rs`.

**Allow mask**: the set of effects a caller grants, as bits.

**Arena**: a block of memory handed out front to back and freed all at once.

**Breaker (circuit breaker)**: a switch that, once tripped, makes a component refuse work until someone resets it.

**CEGIS**: counterexample-guided inductive synthesis; propose, check, learn from the failure, try again.

**Content addressing**: naming data by the hash of its contents.

**CRC16**: a 16-bit checksum that catches accidental corruption.

**Effect**: something a function does beyond computing a result, such as network or file access.

**FBIP (functional but in place)**: updating a value in place when nothing else references it, so pure code avoids copying.

**Garbage collector (GC)**: a runtime component that finds and frees unused memory in the background.

**Hash**: a short fingerprint of data; any change to the data changes the fingerprint.

**JVM**: the Java Virtual Machine, which runs Java and related languages.

**Join-semilattice**: a set with a merge operation that is commutative, associative and idempotent, so merge order doesn't matter.

**MCP (Model Context Protocol)**: a protocol for exposing tools to AI assistants over JSON-RPC.

**Merkle root**: one hash summarizing many items, built as a tree of hashes; any change to any item changes the root.

**`no_std`**: Rust code that doesn't depend on an operating system, so it can run on microcontrollers or inside other runtimes.

**Opcode**: a single bytecode instruction.

**Reflection**: runtime inspection and modification of code, including bypassing access rules.

**TCO**: total cost of ownership.

**WIT**: WebAssembly Interface Types, the interface language of the WebAssembly Component Model.
