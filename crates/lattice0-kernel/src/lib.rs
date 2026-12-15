//! `lattice0-kernel`: small, allocation-free building blocks for the Lattice 0
//! prototype.
//!
//! Everything here is `#![no_std]`, contains no `unsafe`, and does not panic on
//! caller input; errors are returned as values.
//!
//! | Module | What it does |
//! |---|---|
//! | [`arena`] | Fixed-capacity bump arena with same-size in-place overwrite, plus CRC16-CCITT |
//! | [`align`] | Overflow-checked power-of-two alignment |
//! | [`consensus`] | Pointwise-max merge of `u64` vectors (a join-semilattice) |
//! | [`effects`] | Effect bit constants |
//! | [`lifter`] | Toy effect inference over a 9-opcode subset of JVM bytecode |
//! | [`cegis`] | Bounded retry/admission state machine for candidate code |
#![no_std]
#![forbid(unsafe_code)]

pub mod align;
pub mod arena;
pub mod cegis;
pub mod consensus;
pub mod effects;
pub mod lifter;
