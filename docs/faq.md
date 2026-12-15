# FAQ

**Is Lattice 0 a programming language?**
Not yet. It's a design for a runtime and code store, with a small tested core in this repo. A surface language is not part of the current plan.

**Can I run my Java code on it?**
No. The lifter is a model of how Java bytecode would be checked on the way in; it doesn't read `.class` files yet. See [Status](status.md).

**Are the cost savings real?**
They are the output of a formula with assumed inputs. See [Cost model](cost-model.md) for how to plug in your own and how sensitive the result is.

**Why Rust and Python?**
Rust for the kernel: no garbage collector, no OS dependency, and the compiler enforces memory safety without `unsafe`. Python for tools that benefit from being quick to read and change.

**Why `no_std`?**
So the kernel can run anywhere: inside WebAssembly, on embedded hardware, or inside another runtime, without dragging in an operating system.

**Why does the firewall block certain project names?**
They're the author's protected projects; the gateway is meant to refuse tool calls that touch them. Edit `PROTECTED_SCOPES` for your own use.

**Earlier versions blocked the word "natural". Is that fixed?**
Yes. Matching is whole-word now, with tests for both the false positives and the true positives.

**Is there a server I can connect an AI assistant to?**
Not yet; the firewall is the gate that server will use. It's item 4 on the [roadmap](status.md).

**How do I contribute?**
See [CONTRIBUTING.md](../CONTRIBUTING.md).
