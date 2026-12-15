//! Pointwise-max merge. `max` is commutative, associative and idempotent, so
//! replicas can merge in any order and converge to the same state.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConsensusError {
    DimensionMismatch { lhs: usize, rhs: usize, out: usize },
}

/// Writes the pointwise max of `lhs` and `rhs` into `out`. Time: O(K), Space: O(1).
pub fn calm_lattice_join(lhs: &[u64], rhs: &[u64], out: &mut [u64]) -> Result<(), ConsensusError> {
    if lhs.len() != rhs.len() || lhs.len() != out.len() {
        return Err(ConsensusError::DimensionMismatch {
            lhs: lhs.len(),
            rhs: rhs.len(),
            out: out.len(),
        });
    }
    for ((o, &a), &b) in out.iter_mut().zip(lhs).zip(rhs) {
        *o = a.max(b);
    }
    Ok(())
}
