//! Toy effect inference over a 9-opcode subset of JVM bytecode.
//!
//! This is a model, not a class-file parser: callers supply decoded opcodes,
//! and array loads carry a caller-supplied index interval.

pub use crate::effects::{EFF_FS_READ, EFF_MEM_MUTATE, EFF_NET_TLS, EFF_PURE, EFF_REFLECT_UNSAFE};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JvmOpcode {
    ILoad,
    IAdd,
    IReturn,
    ALoad,
    PutField,
    AALoad {
        idx_lo: i64,
        idx_hi: i64,
        arr_len: i64,
    },
    InvokeSocket,
    InvokeFileRead,
    ReflectSetAccessible,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiftError {
    ReflectionQuarantined {
        pc: usize,
    },
    BoundsProofFailed {
        pc: usize,
        idx_lo: i64,
        idx_hi: i64,
        arr_len: i64,
    },
    UnauthorizedEffect {
        mask: u64,
        unauthorized: u64,
    },
}

/// Returns true when every index in `[idx_lo, idx_hi]` is inside an array of
/// length `arr_len`. Time: O(1), Space: O(1).
pub const fn discharge_bounds_proof(idx_lo: i64, idx_hi: i64, arr_len: i64) -> bool {
    arr_len > 0 && idx_lo >= 0 && idx_hi >= idx_lo && idx_hi < arr_len
}

/// Infers the effect mask of `ops` and checks it against `allow_mask`.
/// Reflection is always rejected, as is any array load whose index interval
/// may fall outside the array. Time: O(ops.len()), Space: O(1).
pub fn lift_and_verify_jvm_method(ops: &[JvmOpcode], allow_mask: u64) -> Result<u64, LiftError> {
    let mut effect_mask = EFF_PURE;
    for (pc, &op) in ops.iter().enumerate() {
        match op {
            JvmOpcode::ILoad | JvmOpcode::IAdd | JvmOpcode::IReturn | JvmOpcode::ALoad => {}
            JvmOpcode::PutField => effect_mask |= EFF_MEM_MUTATE,
            JvmOpcode::InvokeSocket => effect_mask |= EFF_NET_TLS,
            JvmOpcode::InvokeFileRead => effect_mask |= EFF_FS_READ,
            JvmOpcode::ReflectSetAccessible => return Err(LiftError::ReflectionQuarantined { pc }),
            JvmOpcode::AALoad {
                idx_lo,
                idx_hi,
                arr_len,
            } => {
                if !discharge_bounds_proof(idx_lo, idx_hi, arr_len) {
                    return Err(LiftError::BoundsProofFailed {
                        pc,
                        idx_lo,
                        idx_hi,
                        arr_len,
                    });
                }
            }
        }
    }
    let unauthorized = effect_mask & !allow_mask;
    if unauthorized != 0 {
        return Err(LiftError::UnauthorizedEffect {
            mask: effect_mask,
            unauthorized,
        });
    }
    Ok(effect_mask)
}
