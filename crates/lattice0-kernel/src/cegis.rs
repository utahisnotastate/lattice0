//! Bounded admission controller: a candidate is checked against a fixed
//! sequence of gates and may be retried at most `R_MAX` times before the
//! controller trips and refuses further work.

use crate::effects::EFF_REFLECT_UNSAFE;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateFailure {
    G1ReflectQuarantine,
    G1CapabilityDenied { unauthorized_bits: u64 },
    G2SmtBoundsFailed,
    G3DiffOracleMismatch { seed_idx: u32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CegisStatus {
    NeedsRepair { attempt: u8, reason: GateFailure },
    Admitted { attempt: u8 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CegisError {
    BudgetExhausted { max_attempts: u8 },
    BreakerTripped,
}

/// Bounded admission state machine. Space: O(1).
pub struct CegisController<const R_MAX: u8> {
    attempts: u8,
    breaker_open: bool,
    admitted: bool,
}

impl<const R_MAX: u8> CegisController<R_MAX> {
    /// Initializes controller. Time: O(1), Space: O(1).
    pub const fn new() -> Self {
        Self {
            attempts: 0,
            breaker_open: false,
            admitted: false,
        }
    }

    /// Number of attempts consumed so far.
    pub const fn attempts(&self) -> u8 {
        self.attempts
    }

    /// True once a candidate has passed every gate.
    pub const fn is_admitted(&self) -> bool {
        self.admitted
    }

    /// True once the retry budget is exhausted.
    pub const fn is_tripped(&self) -> bool {
        self.breaker_open
    }

    /// Evaluates one candidate step. Once admitted, further calls return the
    /// same `Admitted` status without consuming attempts. Time: O(1), Space: O(1).
    pub fn evaluate_step(
        &mut self,
        effect_mask: u64,
        allow_mask: u64,
        smt_bounds_ok: bool,
        first_oracle_mismatch: Option<u32>,
    ) -> Result<CegisStatus, CegisError> {
        if self.breaker_open {
            return Err(CegisError::BreakerTripped);
        }
        if self.admitted {
            return Ok(CegisStatus::Admitted {
                attempt: self.attempts,
            });
        }
        if self.attempts >= R_MAX {
            self.breaker_open = true;
            return Err(CegisError::BudgetExhausted {
                max_attempts: R_MAX,
            });
        }
        self.attempts = self.attempts.saturating_add(1);
        if (effect_mask & EFF_REFLECT_UNSAFE) != 0 {
            return Ok(CegisStatus::NeedsRepair {
                attempt: self.attempts,
                reason: GateFailure::G1ReflectQuarantine,
            });
        }
        let unauthorized = effect_mask & !allow_mask;
        if unauthorized != 0 {
            return Ok(CegisStatus::NeedsRepair {
                attempt: self.attempts,
                reason: GateFailure::G1CapabilityDenied {
                    unauthorized_bits: unauthorized,
                },
            });
        }
        if !smt_bounds_ok {
            return Ok(CegisStatus::NeedsRepair {
                attempt: self.attempts,
                reason: GateFailure::G2SmtBoundsFailed,
            });
        }
        if let Some(seed_idx) = first_oracle_mismatch {
            return Ok(CegisStatus::NeedsRepair {
                attempt: self.attempts,
                reason: GateFailure::G3DiffOracleMismatch { seed_idx },
            });
        }
        self.admitted = true;
        Ok(CegisStatus::Admitted {
            attempt: self.attempts,
        })
    }
}

impl<const R_MAX: u8> Default for CegisController<R_MAX> {
    fn default() -> Self {
        Self::new()
    }
}
