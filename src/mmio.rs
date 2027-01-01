// Licensed under the Apache License, Version 2.0 or the MIT License.
// SPDX-License-Identifier: Apache-2.0 OR MIT
// Copyright Tock Contributors 2026.
// Copyright Better Bytes 2026.

use crate::{Address, AddressRead, AddressWrite, Bus};
use core::num::NonZero;
use core::ptr::{NonNull, read_volatile, without_provenance_mut, write_volatile};

/// Macro to declare the `Mmio32` and `Mmio64` buses.
macro_rules! bus_structs {
    [$($bus:ident[$width:literal])*] => {$(
        #[doc = $width]
        /// bit memory-mapped I/O bus.
        ///
        /// Used with the `#[buses]` attribute of `register_map`.
        pub enum $bus {}

        impl $bus {
            /// # Panics
            /// Panics if this system does not have a
            #[doc = $width]
            /// bit bus.
            #[cfg_attr(not(target_pointer_width = $width), track_caller)]
            const fn width_check() {
                #[cfg(not(target_pointer_width = $width))]
                panic!(concat!(stringify!($bus), " requires a ", $width, "-bit system"));
            }

        }
    )*}
}

bus_structs![Mmio32["32"] Mmio64["64"]];

/// Macro to declare the Mmio*Ptr* structs and provide a few impls for each.
macro_rules! address_structs {
    [$($(#[$docs:meta])* $name:ident($storage:ty)[$width:literal])*] => {$(
        $(#[$docs])*
        ///
        /// **Note: These cannot be used to start or stop DMA operations.** This
        /// type implements the [`Read`](trait@crate::Read) and
        /// [`Write`](trait@crate::Write) operations using volatile operations.
        /// These operations are not synchronizing, which means they do not
        /// create happens-before relationships in the memory model. This means
        /// they cannot be soundly used to start DMA operations, stop DMA
        /// operations, or check if a DMA operation has stopped. See
        /// <https://github.com/rust-lang/unsafe-code-guidelines/issues/615> for
        /// more information.
        #[derive(Clone, Copy)]
        pub struct $name($storage);

        impl $name {
            /// Returns a new MMIO address containing the given pointer.
            ///
            /// # Panics
            /// Panics if this system does not have a
            #[doc = $width]
            /// bit bus.
            #[cfg_attr(not(target_pointer_width = $width), track_caller)]
            #[must_use]
            pub const fn new(ptr: $storage) -> Self {
                <Self as Address>::Bus::width_check();
                Self(ptr)
            }

            /// Returns the inner address.
            ///
            /// Operations defined outside this module should use `address` to access the address
            /// they are operating on.
            #[must_use]
            pub const fn address(self) -> $storage {
                self.0
            }
        }

        // Safety: Mmio* does not expose safe operations to access registers on its own. Instead,
        // it is used through two types:
        // 1. The register accessor structs, which are always !Send + !Sync
        // 2. RegisterSender<>, which is Send if the address is Send but which
        //    guarantees that only one thread can access the registers at a
        //    time. Making Mmio* Send enables RegisterSender<> to work with it.
        unsafe impl Send for $name {}
    )*}
}

address_structs! {
    /// MMIO register address for 32-bit systems.
    Mmio32Ptr(NonNull<()>)["32"]

    /// MMIO register address for 64-bit systems.
    Mmio64Ptr(NonNull<()>)["64"]

    /// MMIO register address for 32-bit systems that can point to a register at
    /// the 0 address.
    Mmio32PtrNullable(*mut ())["32"]

    /// MMIO register address for 64-bit systems that can point to a register at
    /// the 0 address.
    Mmio64PtrNullable(*mut ())["64"]
}

/// Macro to provide impls specific to the non-nullable Mmio*Ptr structs.
macro_rules! impl_nonnull {
    [$($name:ident($bus:ident))*] => {$(
        impl $name {
            /// Constructs a new MMIO pointer from the given numeric address. If
            /// you have an address from a datasheet and want to access it as a
            /// register struct, this is probably the method you want.
            ///
            /// The pointer is created without provenance. That is fine for
            /// accessing MMIO memory, but it means it cannot be used to access
            /// Rust memory. If you want to access Rust memory (i.e. if this is
            /// pointing somewhere other than MMIO memory) then you must use
            /// [`new`](Self::new) to construct this pointer instead.
            ///
            /// # Panics
            /// Panics if the provided address is null, and panics during const
            /// evaluation if the pointer cannot be determined to be null or
            /// not. If you want to access a register at address 0, use one of
            /// the nullable MMIO structs.
            ///
            /// Additionally, panics if this system's bus width does not match
            /// this bus type.
            #[must_use]
            #[track_caller]
            pub const fn from_addr(addr: usize) -> Self {
                $bus::width_check();
                Self(NonNull::without_provenance(NonZero::new(addr).expect("null addr")))
            }
        }

        impl Address for $name {
            type Bus = $bus;

            unsafe fn byte_add(self, offset: usize) -> Self {
                let new_ptr = self.0.as_ptr().wrapping_byte_add(offset);
                // Safety:
                // We know that:
                //
                // 1. self.0 is not null, because it is a NonNull.
                // 2. `offset` remains within this register span and does not
                //    wrap, because of Address::byte_add's safety invariant.
                //
                // Adding a nonnegative offset to a positive address without
                // wrapping is guaranteed to produce a positive result, so
                // new_ptr is not null.
                Self(unsafe { NonNull::new_unchecked(new_ptr) })
            }
        }
    )*}
}

impl_nonnull![Mmio32Ptr(Mmio32) Mmio64Ptr(Mmio64)];

/// Macro to provide impls specific to the Mmio*PtrNullable structs.
macro_rules! impl_nullable {
    [$($name:ident($bus:ident))*] => {$(
        impl $name {
            /// Constructs a new MMIO pointer pointing to the given numeric
            /// address. If you have an address from a datasheet and want to
            /// access it as a register struct, this is probably the method you
            /// want.
            ///
            /// The pointer is created without provenance. That is fine for
            /// accessing MMIO memory, but it means it cannot be used to access
            /// Rust memory. If you want to access Rust memory (i.e. if this is
            /// pointing somewhere other than MMIO memory) then you must use
            /// [`new`](Self::new) to construct this address instead.
            #[must_use]
            pub const fn from_addr(addr: usize) -> Self {
                $bus::width_check();
                Self(without_provenance_mut(addr))
            }
        }

        impl Address for $name {
            type Bus = $bus;

            unsafe fn byte_add(self, offset: usize) -> Self {
                Self(self.0.wrapping_byte_add(offset))
            }
        }
    )*}
}

impl_nullable![Mmio32PtrNullable(Mmio32) Mmio64PtrNullable(Mmio64)];

/// Macro to implement the Bus and AddressRead/AddressWrite traits for the Mmio*
/// structs.
macro_rules! bus_impls {
    [$bus:ident, $nonnull:ident, $nullable:ident, [$($generics:tt)*], $value:ty, $size:literal] => {
        /// Safety: All the bus_impls! invocations have the correct size.
        unsafe impl<$($generics)*> Bus<$value> for $bus {
            const PADDED_SIZE: usize = $size;
        }
        impl<$($generics)*> AddressRead<$value> for $nonnull {
            unsafe fn read(self) -> $value {
                $bus::width_check();
                // AddressRead::read's preconditions guarantee that a readable
                // register with value type $value exists at address self.0, and
                // the caller is responsible for avoiding data races and
                // satisfying any other unsafe invariants of the register.
                unsafe { self.0.cast().read_volatile() }
            }
        }
        impl<$($generics)*> AddressRead<$value> for $nullable {
            unsafe fn read(self) -> $value {
                $bus::width_check();
                // AddressRead::read's preconditions guarantee that a readable
                // register with value type $value exists at address self.0, and
                // the caller is responsible for avoiding data races and
                // satisfying any other unsafe invariants of the register.
                unsafe { read_volatile(self.0.cast_const().cast()) }
            }
        }
        impl<$($generics)*> AddressWrite<$value> for $nonnull {
            unsafe fn write(self, value: $value) {
                $bus::width_check();
                // AddressWrite::write's preconditions guarantee that a writable
                // register with value type $value exists at address self.0, and
                // the caller is responsible for avoiding data races and
                // satisfying any other unsafe invariants of the register.
                unsafe { self.0.cast().write_volatile(value) }
            }
        }
        impl<$($generics)*> AddressWrite<$value> for $nullable {
            unsafe fn write(self, value: $value) {
                $bus::width_check();
                // AddressWrite::write's preconditions guarantee that a writable
                // register with value type $value exists at address self.0, and
                // the caller is responsible for avoiding data races and
                // satisfying any other unsafe invariants of the register.
                unsafe { write_volatile(self.0.cast(), value) }
            }
        }
    }
}

bus_impls!(Mmio32, Mmio32Ptr, Mmio32PtrNullable, [], u8, 1);
bus_impls!(Mmio32, Mmio32Ptr, Mmio32PtrNullable, [], u16, 2);
bus_impls!(Mmio32, Mmio32Ptr, Mmio32PtrNullable, [], u32, 4);
bus_impls!(Mmio32, Mmio32Ptr, Mmio32PtrNullable, [], u64, 8);
bus_impls!(Mmio32, Mmio32Ptr, Mmio32PtrNullable, [], usize, 4);
bus_impls!(Mmio32, Mmio32Ptr, Mmio32PtrNullable, [T: Sized], *const T, 4);
bus_impls!(Mmio32, Mmio32Ptr, Mmio32PtrNullable, [T: Sized], *mut T, 4);
bus_impls!(Mmio64, Mmio64Ptr, Mmio64PtrNullable, [], u8, 1);
bus_impls!(Mmio64, Mmio64Ptr, Mmio64PtrNullable, [], u16, 2);
bus_impls!(Mmio64, Mmio64Ptr, Mmio64PtrNullable, [], u32, 4);
bus_impls!(Mmio64, Mmio64Ptr, Mmio64PtrNullable, [], u64, 8);
bus_impls!(Mmio64, Mmio64Ptr, Mmio64PtrNullable, [], u128, 16);
bus_impls!(Mmio64, Mmio64Ptr, Mmio64PtrNullable, [], usize, 8);
bus_impls!(Mmio64, Mmio64Ptr, Mmio64PtrNullable, [T: Sized], *const T, 8);
bus_impls!(Mmio64, Mmio64Ptr, Mmio64PtrNullable, [T: Sized], *mut T, 8);

/// An alias for [`register_map!`](crate::register_map) with `#![buses(Mmio32)]`
/// at the top. In other words:
/// ```
/// use tock_registers::{register_map_mmio32, Mmio32};
/// register_map_mmio32! {
///     // Register definitions here
/// }
/// ```
/// is equivalent to:
/// ```
/// use tock_registers::{register_map, Mmio32};
/// register_map! {
///     #![buses(Mmio32)]
///     // Register definitions here
/// }
/// ```
// Note: Anytime this is changed, expand_macros should be updated as well, as it has to duplicate
// this definition!
#[cfg(feature = "proc_macros")]
#[macro_export]
macro_rules! register_map_mmio32 {
    {$($arguments:tt)*} => {
        $crate::internal::register_map!($crate #![buses($crate::Mmio32)] $($arguments)*);
    }
}

/// An alias for [`register_map!`](crate::register_map) with `#![buses(Mmio64)]`
/// at the top. In other words:
/// ```
/// use tock_registers::{register_map_mmio64, Mmio64};
/// register_map_mmio64! {
///     // Register definitions here
/// }
/// ```
/// is equivalent to:
/// ```
/// use tock_registers::{register_map, Mmio64};
/// register_map! {
///     #![buses(Mmio64)]
///     // Register definitions here
/// }
/// ```
// Note: Anytime this is changed, expand_macros should be updated as well, as it has to duplicate
// this definition!
#[cfg(feature = "proc_macros")]
#[macro_export]
macro_rules! register_map_mmio64 {
    {$($arguments:tt)*} => {
        $crate::internal::register_map!($crate #![buses($crate::Mmio64)] $($arguments)*);
    }
}
