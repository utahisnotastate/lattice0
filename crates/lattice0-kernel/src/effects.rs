//! Effect bits shared by the lifter and the admission controller.
//!
//! An effect mask is a `u64` bitset. A caller grants a set of effects with an
//! allow mask; anything outside it is rejected.

/// No observable effects.
pub const EFF_PURE: u64 = 0;
/// Opens a network connection.
pub const EFF_NET_TLS: u64 = 1 << 0;
/// Reads from the file system.
pub const EFF_FS_READ: u64 = 1 << 1;
/// Mutates heap state (e.g. a field write).
pub const EFF_MEM_MUTATE: u64 = 1 << 2;
/// Uses reflection to bypass access checks. Never admitted.
pub const EFF_REFLECT_UNSAFE: u64 = 1 << 3;
