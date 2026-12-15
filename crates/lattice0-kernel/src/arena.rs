//! Fixed-capacity bump arena and CRC16-CCITT.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KernelError {
    ArenaOutOfMemory { requested: usize, remaining: usize },
    InvalidHandle { offset: usize, len: usize },
    FbipSizeMismatch { expected: usize, actual: usize },
    CrcMismatch { expected: u16, computed: u16 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArenaSlice {
    pub offset: usize,
    pub len: usize,
}

/// Fixed-capacity bump arena. Allocations are freed all at once with
/// [`LexicalArena::reset_scope`]; a live slice can be overwritten in place with
/// data of the same length via [`LexicalArena::fbip_reuse`].
/// Space: O(CAP) static memory.
pub struct LexicalArena<const CAP: usize> {
    buf: [u8; CAP],
    cursor: usize,
}

impl<const CAP: usize> LexicalArena<CAP> {
    /// Creates an empty lexical arena. Time: O(CAP), Space: O(CAP).
    pub const fn new() -> Self {
        Self {
            buf: [0u8; CAP],
            cursor: 0,
        }
    }

    /// Allocates and copies `data`. Time: O(data.len()), Space: O(data.len()).
    pub fn alloc_copy(&mut self, data: &[u8]) -> Result<ArenaSlice, KernelError> {
        let len = data.len();
        let remaining = CAP.saturating_sub(self.cursor);
        if len > remaining {
            return Err(KernelError::ArenaOutOfMemory {
                requested: len,
                remaining,
            });
        }
        let start = self.cursor;
        let end = start + len;
        self.buf[start..end].copy_from_slice(data);
        self.cursor = end;
        Ok(ArenaSlice { offset: start, len })
    }

    /// Overwrites a live allocation in place ("functional but in place"). The
    /// new data must be exactly the same length. Time: O(new_data.len()), Space: O(1).
    pub fn fbip_reuse(
        &mut self,
        handle: ArenaSlice,
        new_data: &[u8],
    ) -> Result<ArenaSlice, KernelError> {
        if new_data.len() != handle.len {
            return Err(KernelError::FbipSizeMismatch {
                expected: handle.len,
                actual: new_data.len(),
            });
        }
        let end = handle.offset.saturating_add(handle.len);
        if end > self.cursor {
            return Err(KernelError::InvalidHandle {
                offset: handle.offset,
                len: handle.len,
            });
        }
        self.buf[handle.offset..end].copy_from_slice(new_data);
        Ok(handle)
    }

    /// Bytes still available.
    pub const fn remaining(&self) -> usize {
        CAP - self.cursor
    }

    /// Borrows an immutable slice view. Time: O(1), Space: O(1).
    pub fn read(&self, handle: ArenaSlice) -> Result<&[u8], KernelError> {
        let end = handle.offset.saturating_add(handle.len);
        if end > self.cursor {
            return Err(KernelError::InvalidHandle {
                offset: handle.offset,
                len: handle.len,
            });
        }
        Ok(&self.buf[handle.offset..end])
    }

    /// Frees every allocation at once. Handles issued before the reset become
    /// invalid (reads through them fail until the cursor passes them again). Time: O(1), Space: O(1).
    pub fn reset_scope(&mut self) {
        self.cursor = 0;
    }
}

/// Computes CRC16-CCITT (poly 0x1021, init 0xFFFF). Time: O(data.len()), Space: O(1).
pub fn crc16_ccitt(data: &[u8]) -> u16 {
    let mut crc: u16 = 0xFFFF;
    for &byte in data {
        crc ^= (byte as u16) << 8;
        let mut bit = 0;
        while bit < 8 {
            crc = if (crc & 0x8000) != 0 {
                (crc << 1) ^ 0x1021
            } else {
                crc << 1
            };
            bit += 1;
        }
    }
    crc
}

impl<const CAP: usize> Default for LexicalArena<CAP> {
    fn default() -> Self {
        Self::new()
    }
}

/// Checks `data` against an expected CRC16-CCITT value.
pub fn verify_crc16(data: &[u8], expected: u16) -> Result<(), KernelError> {
    let computed = crc16_ccitt(data);
    if computed == expected {
        Ok(())
    } else {
        Err(KernelError::CrcMismatch { expected, computed })
    }
}
