// Licensed under the Apache License, Version 2.0 or the MIT License.
// SPDX-License-Identifier: Apache-2.0 OR MIT
// Copyright Tock Contributors 2026.
// Copyright Better Bytes 2026.

//! The address types provided by tock-registers
//! (Mmio32Ptr/Mmio64Ptr/Mmio32PtrNullable/Mmio64PtrNullable) implement
//! AddressRead/AddressWrite on every platform, including platforms that they
//! don't match. That is a backwards-compatibility feature that is necessary to
//! make it practical to migrate legacy code onto [register_map]. However, other
//! buses do NOT need to do that. This example shows how a bus can support
//! operations on ONLY the target architecture it is meant for, and serves as a
//! test to make sure that [register_map]'s generated code does not break that
//! functionality.

use core::marker::PhantomData;
use tock_registers::{Bus, Read, register_map};

/// A Bus for x86's port I/O. This only implements byte-sized reads to limit the size of this
/// example.
pub enum Ports {}

// `register_map!` emits offset tests that run regardless of what target the
// code is built for, including unit test environments. Those tests depend on
// the Bus trait. Therefore, we cannot put #[cfg(target_arch = ...)] on the Bus
// implementation.
// Safety: Byte registers are 1 apart in I/O ports.
unsafe impl Bus<u8> for Ports {
    const PADDED_SIZE: usize = 1;
}

/// Address type for an x86 port.
#[derive(Clone, Copy)]
pub struct Port {
    #[cfg_attr(not(target_arch = "x86"), expect(unused))]
    number: u16,
    _phantom: PhantomData<*mut ()>,
}

impl Port {
    /// Returns a new Port with the given number.
    #[cfg(target_arch = "x86")]
    #[must_use]
    pub fn new(number: u16) -> Self {
        Self {
            number,
            _phantom: PhantomData,
        }
    }
}

#[cfg(target_arch = "x86")]
impl tock_registers::Address for Port {
    type Bus = Ports;
    unsafe fn byte_add(self, offset: usize) -> Port {
        Port {
            number: self.number + offset as u16,
            _phantom: PhantomData,
        }
    }
}

#[cfg(target_arch = "x86")]
impl tock_registers::AddressRead<u8> for Port {
    unsafe fn read(self) -> u8 {
        0
    }
}

register_map! {
    #[buses(Ports)]
    registers {
        0 => status: u8 { Read },
    }
}

fn main() {
    #[cfg(target_arch = "x86")]
    {
        use registers::Interface;
        let real = unsafe { registers::Real::new(Port::new(1)) };
        real.status().get();
    }
}
