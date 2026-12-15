# Lattice 0 documentation

Pick the path that fits you. Every page is short, and none assumes you've read the others.

| You are... | Start here | Then |
|---|---|---|
| **New to all of this** and want the big idea | [Lattice 0 in plain English](plain-english.md) | [Glossary](glossary.md) |
| **Want to run it** in five minutes | [Getting started](getting-started.md) | The two tours in that page |
| **A Rust developer** | [Kernel guide](kernel.md) | `crates/lattice0-kernel/tests/kernel.rs` |
| **A Python developer** | [Python guide](python.md) | `tests/` |
| **Security-minded** | [Security model](security.md) | [Python guide: firewall](python.md#firewall) |
| **A manager, investor or recruiter** | [Lattice 0 in plain English](plain-english.md) | [Cost model](cost-model.md), [Status](status.md) |
| **A researcher or language designer** | [Concepts](concepts.md) | [Status and roadmap](status.md) |
| **Want to contribute** | [Contributing](../CONTRIBUTING.md) | [Status and roadmap](status.md) |

Also: [FAQ](faq.md).

## One-paragraph summary

Lattice 0 is a design for a runtime where code is identified by a hash of its contents, every function declares what it is allowed to do (touch the network, read files, mutate memory), and memory is reclaimed in whole scopes instead of by a garbage collector. This repository contains a small, tested first slice: a Rust library with no operating-system dependencies, and a few Python tools. The full runtime is on the [roadmap](status.md), not built yet.
