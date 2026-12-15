# Kernel guide (Rust)

`lattice0-kernel` is a `#![no_std]` crate with `unsafe_code = "forbid"`. It allocates nothing on the heap and returns errors as values. It builds for bare-metal targets (CI checks `thumbv7em-none-eabihf`).

Add it from a path or git dependency:

```toml
[dependencies]
lattice0-kernel = { git = "https://github.com/utahisnotastate/lattice0" }
```

A runnable walkthrough of every module is in [`examples/tour.rs`](../crates/lattice0-kernel/examples/tour.rs).

## `arena`

```rust
use lattice0_kernel::arena::{LexicalArena, KernelError};

let mut a = LexicalArena::<1024>::new();        // capacity is a const generic
let h = a.alloc_copy(b"abc")?;                  // -> ArenaSlice { offset, len }
a.fbip_reuse(h, b"xyz")?;                       // same length only
assert_eq!(a.read(h)?, b"xyz");
a.reset_scope();                                // frees everything, O(1)
```

| Function | Errors |
|---|---|
| `alloc_copy(&[u8])` | `ArenaOutOfMemory { requested, remaining }` |
| `fbip_reuse(handle, &[u8])` | `FbipSizeMismatch`, `InvalidHandle` |
| `read(handle)` | `InvalidHandle` (beyond the cursor, or offset+len overflows) |
| `remaining()` | none |

Handles are plain offsets, not borrows. After `reset_scope`, an old handle reads as invalid until new allocations pass its range again; treat handles as scoped to the arena generation that produced them.

`crc16_ccitt(&[u8]) -> u16` implements CRC-16/CCITT-FALSE (poly `0x1021`, init `0xFFFF`; check value `0x29B1` for `"123456789"`). `verify_crc16(data, expected)` returns `CrcMismatch { expected, computed }` on failure. CRC catches accidental corruption, not deliberate tampering; use the Merkle module for that.

## `align`

```rust
use lattice0_kernel::align::{align_up_checked, AlignError};
assert_eq!(align_up_checked(13, 8), Ok(16));
assert_eq!(align_up_checked(1, 12), Err(AlignError::NotPowerOfTwo { align: 12 }));
assert!(matches!(align_up_checked(usize::MAX, 2), Err(AlignError::Overflow { .. })));
```

## `consensus`

```rust
use lattice0_kernel::consensus::calm_lattice_join;
let mut out = [0u64; 3];
calm_lattice_join(&[1, 5, 3], &[4, 2, 3], &mut out)?;   // out == [4, 5, 3]
```

All three slices must be the same length, otherwise `DimensionMismatch { lhs, rhs, out }`.

## `effects`

| Constant | Bit | Meaning |
|---|---|---|
| `EFF_PURE` | none | no effects |
| `EFF_NET_TLS` | 0 | network |
| `EFF_FS_READ` | 1 | file read |
| `EFF_MEM_MUTATE` | 2 | heap mutation |
| `EFF_REFLECT_UNSAFE` | 3 | reflection bypass; never admitted |

## `lifter`

```rust
use lattice0_kernel::lifter::{lift_and_verify_jvm_method, JvmOpcode, LiftError};
use lattice0_kernel::effects::*;

let ops = [JvmOpcode::InvokeFileRead, JvmOpcode::PutField];
assert_eq!(lift_and_verify_jvm_method(&ops, EFF_FS_READ | EFF_MEM_MUTATE), Ok(EFF_FS_READ | EFF_MEM_MUTATE));
```

| Opcode | Effect |
|---|---|
| `ILoad`, `IAdd`, `IReturn`, `ALoad` | none |
| `PutField` | `MEM_MUTATE` |
| `InvokeSocket` | `NET_TLS` |
| `InvokeFileRead` | `FS_READ` |
| `AALoad { idx_lo, idx_hi, arr_len }` | none, but requires `0 ≤ idx_lo ≤ idx_hi < arr_len` |
| `ReflectSetAccessible` | always `ReflectionQuarantined { pc }` |

If the union of effects exceeds the allow mask: `UnauthorizedEffect { mask, unauthorized }`.

## `cegis`

```rust
use lattice0_kernel::cegis::{CegisController, CegisStatus};
let mut c = CegisController::<5>::new();            // budget of 5 attempts
match c.evaluate_step(effect_mask, allow_mask, bounds_ok, first_oracle_mismatch) {
    Ok(CegisStatus::Admitted { attempt }) => { /* done */ }
    Ok(CegisStatus::NeedsRepair { reason, .. }) => { /* fix `reason`, try again */ }
    Err(e) => { /* BudgetExhausted or BreakerTripped */ }
}
```

Gates run in order and the first failure is reported: `G1ReflectQuarantine`, `G1CapabilityDenied { unauthorized_bits }`, `G2SmtBoundsFailed`, `G3DiffOracleMismatch { seed_idx }`. Once admitted, further calls return the same `Admitted` without using budget. After `R_MAX` attempts the controller trips permanently; `is_tripped()`, `is_admitted()` and `attempts()` expose state.
