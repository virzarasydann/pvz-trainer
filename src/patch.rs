use thiserror::Error;

use crate::process::MemoryBackend;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Patch {
    pub id: &'static str,
    pub address: u32,
    pub original: Vec<u8>,
    pub replacement: Vec<u8>,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum PatchError {
    #[error("Patch cannot be empty")]
    EmptyPatch,
    #[error("Patch length mismatch: expected {expected}, got {actual}")]
    LengthMismatch { expected: usize, actual: usize },
    #[error("Patch '{0}' is already applied")]
    AlreadyApplied(&'static str),
    #[error("Patch '{id}' at 0x{address:08X} overlaps existing patch '{existing}'")]
    Overlap {
        id: &'static str,
        address: u32,
        existing: &'static str,
    },
    #[error("Original byte mismatch for '{id}' at 0x{address:08X}: expected {expected:02X?}, got {actual:02X?}")]
    OriginalMismatch {
        id: &'static str,
        address: u32,
        expected: Vec<u8>,
        actual: Vec<u8>,
    },
    #[error("Patch '{0}' is not currently applied")]
    NotApplied(&'static str),
    #[error("Memory error: {0}")]
    Memory(String),
}

struct AppliedPatch {
    id: &'static str,
    address: u32,
    original: Vec<u8>,
}

impl AppliedPatch {
    fn range_end(&self) -> u64 {
        self.address as u64 + self.original.len() as u64
    }
}

pub struct PatchManager<B: MemoryBackend> {
    backend: B,
    applied: Vec<AppliedPatch>,
}

impl<B: MemoryBackend> PatchManager<B> {
    pub fn new(backend: B) -> Self {
        Self {
            backend,
            applied: Vec::new(),
        }
    }

    pub fn backend(&self) -> &B {
        &self.backend
    }

    pub fn backend_mut(&mut self) -> &mut B {
        &mut self.backend
    }

    pub fn is_applied(&self, id: &'static str) -> bool {
        self.applied.iter().any(|p| p.id == id)
    }

    pub fn applied_ids(&self) -> Vec<&'static str> {
        self.applied.iter().map(|p| p.id).collect()
    }

    pub fn apply(&mut self, patch: Patch) -> Result<(), PatchError> {
        if patch.original.is_empty() && patch.replacement.is_empty() {
            return Err(PatchError::EmptyPatch);
        }
        if patch.original.len() != patch.replacement.len() {
            return Err(PatchError::LengthMismatch {
                expected: patch.original.len(),
                actual: patch.replacement.len(),
            });
        }
        if self.is_applied(patch.id) {
            return Err(PatchError::AlreadyApplied(patch.id));
        }

        let start = patch.address as u64;
        let end = start + patch.original.len() as u64;
        for existing in &self.applied {
            let ex_start = existing.address as u64;
            let ex_end = existing.range_end();
            if start < ex_end && ex_start < end {
                return Err(PatchError::Overlap {
                    id: patch.id,
                    address: patch.address,
                    existing: existing.id,
                });
            }
        }

        let mut actual = vec![0u8; patch.original.len()];
        self.backend
            .read(patch.address, &mut actual)
            .map_err(|e| PatchError::Memory(e.to_string()))?;
        if actual != patch.original {
            return Err(PatchError::OriginalMismatch {
                id: patch.id,
                address: patch.address,
                expected: patch.original,
                actual,
            });
        }

        self.backend
            .write(patch.address, &patch.replacement)
            .map_err(|e| PatchError::Memory(e.to_string()))?;

        self.applied.push(AppliedPatch {
            id: patch.id,
            address: patch.address,
            original: patch.original,
        });
        Ok(())
    }

    pub fn restore(&mut self, id: &'static str) -> Result<(), PatchError> {
        let idx = self
            .applied
            .iter()
            .position(|p| p.id == id)
            .ok_or(PatchError::NotApplied(id))?;
        let entry = &self.applied[idx];
        self.backend
            .write(entry.address, &entry.original)
            .map_err(|e| PatchError::Memory(e.to_string()))?;
        self.applied.remove(idx);
        Ok(())
    }

    pub fn restore_all(&mut self) -> Result<(), PatchError> {
        let mut first_err = None;
        while let Some(entry) = self.applied.pop() {
            if let Err(e) = self.backend.write(entry.address, &entry.original) {
                log::error!(
                    "Failed to restore patch '{}' at 0x{:08X}: {}",
                    entry.id,
                    entry.address,
                    e
                );
                if first_err.is_none() {
                    first_err = Some(PatchError::Memory(e.to_string()));
                }
            }
        }
        match first_err {
            Some(err) => Err(err),
            None => Ok(()),
        }
    }

    pub fn discard_all(&mut self) {
        self.applied.clear();
    }
}

impl<B: MemoryBackend> Drop for PatchManager<B> {
    fn drop(&mut self) {
        let _ = self.restore_all();
    }
}
