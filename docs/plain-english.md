# Lattice 0 in plain English

*No programming background needed.*

## The problem

Most big companies run thousands of small programs ("services") written in languages like Java. Three things make that expensive and risky:

1. **"Which version is this?"** Programs are built from parts that other people wrote, identified by a name and a version number like `logging 2.17`. Two machines can disagree about what `2.17` contains, and a malicious part can sneak in under a trusted name.
2. **"What is this allowed to do?"** Any part of a program can usually do anything: open a network connection, read files, change memory. You find out what it *actually* does after something goes wrong.
3. **"Who cleans up?"** Memory is reclaimed by a background "garbage collector" that pauses or slows the program at moments nobody chooses, and needs extra memory headroom to work well.

## The Lattice 0 idea

1. **Name things by their fingerprint.** Each piece of code is identified by a cryptographic hash of its contents. If the contents change, the name changes. There is nothing to disagree about.
2. **Write the permissions on the label.** Every function carries a list of the things it may do. Before code is admitted, the system checks that list against what it's been granted. Anything that tries to sneak past the rules (like Java's reflection tricks) is refused outright.
3. **Clean up by the room, not by the item.** Memory is handed out from "arenas", and when a task finishes, the whole arena is wiped in one step. No background collector.

## Analogy

Think of a warehouse:

- Today, boxes are labelled with a product name and a version sticker, workers can open any box and walk into any room, and a cleaning crew wanders around picking up trash whenever it feels like it.
- In Lattice 0, every box is labelled with a tamper-evident seal of its exact contents, every worker carries a badge that lists the rooms they may enter, and each room is cleared completely at the end of each shift.

## What exists today

A small working core, with tests:

- the "room" memory system (arenas),
- the "badge check" (effect masks and an admission controller),
- a model of checking what old Java code does before letting it in,
- a gatekeeper for AI-tool requests (the firewall),
- a tamper check for collections of files (Merkle roots),
- a cost calculator that lets you plug in your own numbers.

The full runtime, the content-addressed code store and real benchmarks are planned. See [Status and roadmap](status.md).

## Why it's interesting

It goes after the causes of these problems instead of adding tools around them. That's a harder, longer path, and this repo is honest that it's early. But each piece here is small, tested, and works on its own.
