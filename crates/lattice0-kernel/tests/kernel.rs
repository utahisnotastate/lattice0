use lattice0_kernel::align::{align_up_checked, AlignError};
use lattice0_kernel::arena::{crc16_ccitt, verify_crc16, ArenaSlice, KernelError, LexicalArena};
use lattice0_kernel::cegis::{CegisController, CegisError, CegisStatus, GateFailure};
use lattice0_kernel::consensus::{calm_lattice_join, ConsensusError};
use lattice0_kernel::effects::*;
use lattice0_kernel::lifter::{
    discharge_bounds_proof, lift_and_verify_jvm_method, JvmOpcode, LiftError,
};

// ---------- arena ----------

#[test]
fn arena_alloc_read_roundtrip() {
    let mut a = LexicalArena::<16>::new();
    let h1 = a.alloc_copy(b"abc").unwrap();
    let h2 = a.alloc_copy(b"defg").unwrap();
    assert_eq!(h1, ArenaSlice { offset: 0, len: 3 });
    assert_eq!(h2, ArenaSlice { offset: 3, len: 4 });
    assert_eq!(a.read(h1).unwrap(), b"abc");
    assert_eq!(a.read(h2).unwrap(), b"defg");
    assert_eq!(a.remaining(), 9);
}

#[test]
fn arena_out_of_memory() {
    let mut a = LexicalArena::<4>::new();
    a.alloc_copy(b"abc").unwrap();
    assert_eq!(
        a.alloc_copy(b"de"),
        Err(KernelError::ArenaOutOfMemory {
            requested: 2,
            remaining: 1
        })
    );
    // Exactly filling the arena is fine.
    a.alloc_copy(b"d").unwrap();
    assert_eq!(a.remaining(), 0);
}

#[test]
fn arena_zero_capacity_and_empty_alloc() {
    let mut a = LexicalArena::<0>::new();
    let h = a.alloc_copy(b"").unwrap();
    assert_eq!(a.read(h).unwrap(), b"");
    assert!(a.alloc_copy(b"x").is_err());
}

#[test]
fn arena_fbip_reuse() {
    let mut a = LexicalArena::<8>::new();
    let h = a.alloc_copy(b"aaaa").unwrap();
    a.fbip_reuse(h, b"bbbb").unwrap();
    assert_eq!(a.read(h).unwrap(), b"bbbb");
    assert_eq!(
        a.fbip_reuse(h, b"ccc"),
        Err(KernelError::FbipSizeMismatch {
            expected: 4,
            actual: 3
        })
    );
}

#[test]
fn arena_rejects_bad_handles() {
    let mut a = LexicalArena::<8>::new();
    a.alloc_copy(b"ab").unwrap();
    let past_cursor = ArenaSlice { offset: 1, len: 4 };
    assert!(matches!(
        a.read(past_cursor),
        Err(KernelError::InvalidHandle { .. })
    ));
    let overflowing = ArenaSlice {
        offset: usize::MAX,
        len: 2,
    };
    assert!(matches!(
        a.read(overflowing),
        Err(KernelError::InvalidHandle { .. })
    ));
    assert!(matches!(
        a.fbip_reuse(overflowing, b"xy"),
        Err(KernelError::InvalidHandle { .. })
    ));
}

#[test]
fn arena_reset_invalidates_handles() {
    let mut a = LexicalArena::<8>::new();
    let h = a.alloc_copy(b"abcd").unwrap();
    a.reset_scope();
    assert_eq!(a.remaining(), 8);
    assert!(a.read(h).is_err());
}

#[test]
fn crc16_ccitt_false_check_value() {
    // Standard check value for CRC-16/CCITT-FALSE over "123456789".
    assert_eq!(crc16_ccitt(b"123456789"), 0x29B1);
    assert_eq!(crc16_ccitt(b""), 0xFFFF);
    assert!(verify_crc16(b"123456789", 0x29B1).is_ok());
    assert_eq!(
        verify_crc16(b"123456788", 0x29B1),
        Err(KernelError::CrcMismatch {
            expected: 0x29B1,
            computed: crc16_ccitt(b"123456788")
        })
    );
}

// ---------- align ----------

#[test]
fn align_basic() {
    assert_eq!(align_up_checked(0, 8), Ok(0));
    assert_eq!(align_up_checked(1, 8), Ok(8));
    assert_eq!(align_up_checked(8, 8), Ok(8));
    assert_eq!(align_up_checked(9, 1), Ok(9));
    assert_eq!(align_up_checked(4097, 4096), Ok(8192));
}

#[test]
fn align_rejects_non_power_of_two() {
    assert_eq!(
        align_up_checked(1, 0),
        Err(AlignError::NotPowerOfTwo { align: 0 })
    );
    assert_eq!(
        align_up_checked(1, 12),
        Err(AlignError::NotPowerOfTwo { align: 12 })
    );
}

#[test]
fn align_overflow_is_an_error() {
    assert_eq!(
        align_up_checked(usize::MAX, 2),
        Err(AlignError::Overflow {
            offset: usize::MAX,
            align: 2
        })
    );
}

// ---------- consensus ----------

#[test]
fn join_is_pointwise_max() {
    let mut out = [0u64; 3];
    calm_lattice_join(&[1, 5, 3], &[4, 2, 3], &mut out).unwrap();
    assert_eq!(out, [4, 5, 3]);
}

#[test]
fn join_laws_hold_on_samples() {
    let xs: [[u64; 3]; 4] = [[0, 0, 0], [1, 9, 2], [7, 3, 3], [u64::MAX, 0, 5]];
    let join = |a: &[u64; 3], b: &[u64; 3]| {
        let mut o = [0u64; 3];
        calm_lattice_join(a, b, &mut o).unwrap();
        o
    };
    for a in &xs {
        assert_eq!(join(a, a), *a, "idempotent");
        for b in &xs {
            assert_eq!(join(a, b), join(b, a), "commutative");
            for c in &xs {
                assert_eq!(join(&join(a, b), c), join(a, &join(b, c)), "associative");
            }
        }
    }
}

#[test]
fn join_dimension_mismatch() {
    let mut out = [0u64; 2];
    assert_eq!(
        calm_lattice_join(&[1, 2], &[1, 2, 3], &mut out),
        Err(ConsensusError::DimensionMismatch {
            lhs: 2,
            rhs: 3,
            out: 2
        })
    );
    let mut short = [0u64; 1];
    assert!(calm_lattice_join(&[1, 2], &[3, 4], &mut short).is_err());
}

// ---------- lifter ----------

#[test]
fn lifter_pure_method() {
    let ops = [
        JvmOpcode::ILoad,
        JvmOpcode::ILoad,
        JvmOpcode::IAdd,
        JvmOpcode::IReturn,
    ];
    assert_eq!(lift_and_verify_jvm_method(&ops, EFF_PURE), Ok(EFF_PURE));
}

#[test]
fn lifter_collects_effects_and_enforces_allow_mask() {
    let ops = [
        JvmOpcode::InvokeFileRead,
        JvmOpcode::PutField,
        JvmOpcode::InvokeSocket,
    ];
    let all = EFF_FS_READ | EFF_MEM_MUTATE | EFF_NET_TLS;
    assert_eq!(lift_and_verify_jvm_method(&ops, all), Ok(all));
    assert_eq!(
        lift_and_verify_jvm_method(&ops, EFF_FS_READ | EFF_MEM_MUTATE),
        Err(LiftError::UnauthorizedEffect {
            mask: all,
            unauthorized: EFF_NET_TLS
        })
    );
}

#[test]
fn lifter_quarantines_reflection_even_if_allowed() {
    let ops = [JvmOpcode::ALoad, JvmOpcode::ReflectSetAccessible];
    assert_eq!(
        lift_and_verify_jvm_method(&ops, u64::MAX),
        Err(LiftError::ReflectionQuarantined { pc: 1 })
    );
}

#[test]
fn lifter_bounds_checks() {
    assert!(discharge_bounds_proof(0, 9, 10));
    assert!(!discharge_bounds_proof(0, 10, 10));
    assert!(!discharge_bounds_proof(-1, 3, 10));
    assert!(!discharge_bounds_proof(5, 4, 10));
    assert!(!discharge_bounds_proof(0, 0, 0));
    let bad = [JvmOpcode::AALoad {
        idx_lo: 0,
        idx_hi: 10,
        arr_len: 10,
    }];
    assert_eq!(
        lift_and_verify_jvm_method(&bad, EFF_PURE),
        Err(LiftError::BoundsProofFailed {
            pc: 0,
            idx_lo: 0,
            idx_hi: 10,
            arr_len: 10
        })
    );
    let ok = [JvmOpcode::AALoad {
        idx_lo: 0,
        idx_hi: 9,
        arr_len: 10,
    }];
    assert_eq!(lift_and_verify_jvm_method(&ok, EFF_PURE), Ok(EFF_PURE));
}

// ---------- cegis ----------

#[test]
fn cegis_gate_order() {
    let mut c = CegisController::<8>::new();
    assert_eq!(
        c.evaluate_step(EFF_REFLECT_UNSAFE, u64::MAX, true, None),
        Ok(CegisStatus::NeedsRepair {
            attempt: 1,
            reason: GateFailure::G1ReflectQuarantine
        })
    );
    assert_eq!(
        c.evaluate_step(EFF_NET_TLS, EFF_PURE, true, None),
        Ok(CegisStatus::NeedsRepair {
            attempt: 2,
            reason: GateFailure::G1CapabilityDenied {
                unauthorized_bits: EFF_NET_TLS
            }
        })
    );
    assert_eq!(
        c.evaluate_step(EFF_PURE, EFF_PURE, false, None),
        Ok(CegisStatus::NeedsRepair {
            attempt: 3,
            reason: GateFailure::G2SmtBoundsFailed
        })
    );
    assert_eq!(
        c.evaluate_step(EFF_PURE, EFF_PURE, true, Some(7)),
        Ok(CegisStatus::NeedsRepair {
            attempt: 4,
            reason: GateFailure::G3DiffOracleMismatch { seed_idx: 7 }
        })
    );
    assert_eq!(
        c.evaluate_step(EFF_PURE, EFF_PURE, true, None),
        Ok(CegisStatus::Admitted { attempt: 5 })
    );
    assert!(c.is_admitted());
    // Admission is sticky and does not consume budget.
    assert_eq!(
        c.evaluate_step(EFF_NET_TLS, EFF_PURE, false, Some(1)),
        Ok(CegisStatus::Admitted { attempt: 5 })
    );
    assert_eq!(c.attempts(), 5);
}

#[test]
fn cegis_budget_trips_breaker() {
    let mut c = CegisController::<2>::default();
    for _ in 0..2 {
        assert!(matches!(
            c.evaluate_step(EFF_PURE, EFF_PURE, false, None),
            Ok(CegisStatus::NeedsRepair { .. })
        ));
    }
    assert_eq!(
        c.evaluate_step(EFF_PURE, EFF_PURE, true, None),
        Err(CegisError::BudgetExhausted { max_attempts: 2 })
    );
    assert!(c.is_tripped());
    assert_eq!(
        c.evaluate_step(EFF_PURE, EFF_PURE, true, None),
        Err(CegisError::BreakerTripped)
    );
}

#[test]
fn cegis_zero_budget() {
    let mut c = CegisController::<0>::new();
    assert_eq!(
        c.evaluate_step(EFF_PURE, EFF_PURE, true, None),
        Err(CegisError::BudgetExhausted { max_attempts: 0 })
    );
}
