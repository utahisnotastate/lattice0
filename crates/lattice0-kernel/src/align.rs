//! Overflow-checked alignment.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlignError {
    NotPowerOfTwo { align: usize },
    Overflow { offset: usize, align: usize },
}

/// Rounds `offset` up to the next multiple of `align`, which must be a
/// non-zero power of two. Returns an error instead of wrapping on overflow. Time: O(1), Space: O(1).
pub fn align_up_checked(offset: usize, align: usize) -> Result<usize, AlignError> {
    if align == 0 || !align.is_power_of_two() {
        return Err(AlignError::NotPowerOfTwo { align });
    }
    let mask = align - 1;
    let bumped = offset
        .checked_add(mask)
        .ok_or(AlignError::Overflow { offset, align })?;
    Ok(bumped & !mask)
}
