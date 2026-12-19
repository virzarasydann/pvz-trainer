use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use pvz_trainer::patch::{Patch, PatchError, PatchManager};
use pvz_trainer::process::{MemoryBackend, ProcessError};

#[derive(Clone)]
struct FakeMemory {
    bytes: Rc<RefCell<BTreeMap<u32, u8>>>,
}

impl FakeMemory {
    fn from_slice(base: u32, data: &[u8]) -> Self {
        let mut map = BTreeMap::new();
        for (i, b) in data.iter().enumerate() {
            map.insert(base + i as u32, *b);
        }
        Self {
            bytes: Rc::new(RefCell::new(map)),
        }
    }

    fn snapshot(&self, base: u32, len: usize) -> Vec<u8> {
        let map = self.bytes.borrow();
        (0..len).map(|i| map[&(base + i as u32)]).collect()
    }
}

impl MemoryBackend for FakeMemory {
    fn read(&self, addr: u32, buf: &mut [u8]) -> Result<(), ProcessError> {
        let map = self.bytes.borrow();
        for (i, slot) in buf.iter_mut().enumerate() {
            let a = addr.checked_add(i as u32).ok_or(ProcessError::InvalidAddress(addr))?;
            *slot = *map.get(&a).ok_or(ProcessError::InvalidAddress(a))?;
        }
        Ok(())
    }

    fn write(&mut self, addr: u32, bytes: &[u8]) -> Result<(), ProcessError> {
        let mut map = self.bytes.borrow_mut();
        for (i, b) in bytes.iter().enumerate() {
            let a = addr.checked_add(i as u32).ok_or(ProcessError::InvalidAddress(addr))?;
            if !map.contains_key(&a) {
                return Err(ProcessError::InvalidAddress(a));
            }
            map.insert(a, *b);
        }
        Ok(())
    }
}

#[test]
fn refuses_patch_when_original_bytes_mismatch() {
    let base = 0x46B980;
    let mem = FakeMemory::from_slice(base, &[0x90, 0x90, 0x90]);
    let mut mgr = PatchManager::new(mem.clone());

    let err = mgr
        .apply(Patch {
            id: "is_upgrade",
            address: base,
            original: vec![0x83, 0xF8, 0x28],
            replacement: vec![0x32, 0xC0, 0xC3],
        })
        .unwrap_err();

    assert_eq!(
        err,
        PatchError::OriginalMismatch {
            id: "is_upgrade",
            address: base,
            expected: vec![0x83, 0xF8, 0x28],
            actual: vec![0x90, 0x90, 0x90],
        }
    );
    assert_eq!(mem.snapshot(base, 3), vec![0x90, 0x90, 0x90]);
    assert!(!mgr.is_applied("is_upgrade"));
}

#[test]
fn applies_and_restores_on_uncheck() {
    let base = 0x46B980;
    let mem = FakeMemory::from_slice(base, &[0x83, 0xF8, 0x28]);
    let mut mgr = PatchManager::new(mem.clone());

    mgr.apply(Patch {
        id: "is_upgrade",
        address: base,
        original: vec![0x83, 0xF8, 0x28],
        replacement: vec![0x32, 0xC0, 0xC3],
    })
    .unwrap();

    assert_eq!(mem.snapshot(base, 3), vec![0x32, 0xC0, 0xC3]);
    assert!(mgr.is_applied("is_upgrade"));

    mgr.restore("is_upgrade").unwrap();
    assert_eq!(mem.snapshot(base, 3), vec![0x83, 0xF8, 0x28]);
    assert!(!mgr.is_applied("is_upgrade"));
}

#[test]
fn restores_original_bytes_on_drop() {
    let base = 0x41E846;
    let mem = FakeMemory::from_slice(base, &[0x89, 0xB7, 0x78, 0x55, 0x00, 0x00]);
    {
        let mut mgr = PatchManager::new(mem.clone());
        mgr.apply(Patch {
            id: "spend_sun",
            address: base,
            original: vec![0x89, 0xB7, 0x78, 0x55, 0x00, 0x00],
            replacement: vec![0x90; 6],
        })
        .unwrap();
        assert_eq!(mem.snapshot(base, 6), vec![0x90; 6]);
    }
    assert_eq!(mem.snapshot(base, 6), vec![0x89, 0xB7, 0x78, 0x55, 0x00, 0x00]);
}

#[test]
fn rejects_duplicate_and_overlapping_patches() {
    let base = 0x491E4C;
    let mem = FakeMemory::from_slice(base, &[0xFF, 0x47, 0x24, 0x11, 0x22]);
    let mut mgr = PatchManager::new(mem.clone());

    mgr.apply(Patch {
        id: "recharge_inc",
        address: base,
        original: vec![0xFF, 0x47, 0x24],
        replacement: vec![0x90, 0x90, 0x90],
    })
    .unwrap();

    let dup = mgr
        .apply(Patch {
            id: "recharge_inc",
            address: base,
            original: vec![0xFF, 0x47, 0x24],
            replacement: vec![0x90, 0x90, 0x90],
        })
        .unwrap_err();
    assert_eq!(dup, PatchError::AlreadyApplied("recharge_inc"));

    let overlap = mgr
        .apply(Patch {
            id: "overlap_test",
            address: base + 2,
            original: vec![0x90, 0x11],
            replacement: vec![0xAA, 0xBB],
        })
        .unwrap_err();
    assert_eq!(
        overlap,
        PatchError::Overlap {
            id: "overlap_test",
            address: base + 2,
            existing: "recharge_inc",
        }
    );
    assert_eq!(mem.snapshot(base, 5), vec![0x90, 0x90, 0x90, 0x11, 0x22]);
}

#[test]
fn rejects_mismatched_lengths_and_empty_patch() {
    let base = 0x400000;
    let mem = FakeMemory::from_slice(base, &[0x01, 0x02, 0x03]);
    let mut mgr = PatchManager::new(mem);

    let len_err = mgr
        .apply(Patch {
            id: "bad_len",
            address: base,
            original: vec![0x01, 0x02],
            replacement: vec![0x90],
        })
        .unwrap_err();
    assert_eq!(len_err, PatchError::LengthMismatch { expected: 2, actual: 1 });

    let empty_err = mgr
        .apply(Patch {
            id: "empty",
            address: base,
            original: vec![],
            replacement: vec![],
        })
        .unwrap_err();
    assert_eq!(empty_err, PatchError::EmptyPatch);
}
