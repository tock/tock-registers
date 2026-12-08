// Licensed under the Apache License, Version 2.0 or the MIT License.
// SPDX-License-Identifier: Apache-2.0 OR MIT
// Copyright Tock Contributors 2026.

#![cfg(test)]

use core::ptr::{NonNull, null_mut};

#[cfg(not(target_pointer_width = "32"))]
use crate::{Mmio32Ptr, Mmio32PtrNullable};

#[cfg(not(target_pointer_width = "64"))]
use crate::{Mmio64Ptr, Mmio64PtrNullable};

#[cfg(not(target_pointer_width = "32"))]
#[test]
#[should_panic = "Mmio32Ptr requires a 32-bit system"]
fn mmio32ptr_from_addr_width_check() {
    let _ = Mmio32Ptr::from_addr(1);
}

#[cfg(not(target_pointer_width = "32"))]
#[test]
#[should_panic = "Mmio32Ptr requires a 32-bit system"]
fn mmio32ptr_new_width_check() {
    let _ = Mmio32Ptr::new(NonNull::dangling());
}

#[cfg(not(target_pointer_width = "32"))]
#[test]
#[should_panic = "Mmio32PtrNullable requires a 32-bit system"]
fn mmio32ptrnullable_from_addr_width_check() {
    let _ = Mmio32PtrNullable::from_addr(1);
}

#[cfg(not(target_pointer_width = "32"))]
#[test]
#[should_panic = "Mmio32PtrNullable requires a 32-bit system"]
fn mmio32ptrnullable_new_width_check() {
    let _ = Mmio32PtrNullable::new(null_mut());
}

#[cfg(not(target_pointer_width = "64"))]
#[test]
#[should_panic = "Mmio64Ptr requires a 64-bit system"]
fn mmio64ptr_from_addr_width_check() {
    let _ = Mmio64Ptr::from_addr(1);
}

#[cfg(not(target_pointer_width = "64"))]
#[test]
#[should_panic = "Mmio64Ptr requires a 64-bit system"]
fn mmio64ptr_new_width_check() {
    let _ = Mmio64Ptr::new(NonNull::dangling());
}

#[cfg(not(target_pointer_width = "64"))]
#[test]
#[should_panic = "Mmio64PtrNullable requires a 64-bit system"]
fn mmio64ptrnullable_from_addr_width_check() {
    let _ = Mmio64PtrNullable::from_addr(1);
}

#[cfg(not(target_pointer_width = "64"))]
#[test]
#[should_panic = "Mmio64PtrNullable requires a 64-bit system"]
fn mmio64ptrnullable_new_width_check() {
    let _ = Mmio64PtrNullable::new(null_mut());
}
