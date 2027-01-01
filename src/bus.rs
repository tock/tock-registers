// Licensed under the Apache License, Version 2.0 or the MIT License.
// SPDX-License-Identifier: Apache-2.0 OR MIT
// Copyright Tock Contributors 2026.
// Copyright Better Bytes 2026.

use core::marker::PhantomData;

/// An Address refers to a location on a [Bus].
///
/// For example, the [Mmio32Ptr](crate::Mmio32Ptr)/[Mmio64Ptr](crate::Mmio64Ptr)
/// address types point to registers on the
/// [Mmio32](crate::Mmio32)/[Mmio64](crate::Mmio32) buses.
pub trait Address: Copy {
    /// The bus this address points into. The bus type should implement `Bus<T>`
    /// for one or more value types `T`.
    type Bus;

    /// Adds the given offset to this address, returning an address pointing to a later location on
    /// the bus.
    /// # Safety
    /// `self` must point into a register span on the correct bus. The entire
    /// range from `self` to the result (inclusive) must be in bounds of that
    /// register span. In particular, this must not "wrap around" the address
    /// space.
    #[must_use]
    unsafe fn byte_add(self, offset: usize) -> Self;
}

/// A bus, such as [Mmio32](crate::Mmio32) or [Mmio64](crate::Mmio64), that can
/// transport values of type `T`.
///
/// tock-registers supports many different types of registers, including:
///
/// 1. MMIO registers
/// 2. Several types of LiteX registers (these are MMIO, but have padding within
///    the registers that depends on the chip's configuration and the register's
///    data type)
/// 3. x86 port IO
///
/// tock-registers calls each of these classes a "bus", and represents them as
/// types that implement Bus. Bus types are never instantiated and can therefore
/// be empty types.
///
/// # Safety
/// PADDED_SIZE must be correct, as the generated code relies on PADDED_SIZE to calculate register
/// offsets.
pub unsafe trait Bus<T> {
    /// The size that a value of type T takes in this bus' address space.
    // This exists because some peripherals, such as LiteX peripherals and the 16550 UART, have
    // different register spacing on different systems.
    const PADDED_SIZE: usize;
}

/// Used to construct the register accessors, including fields of register blocks and elements of
/// arrays.
///
/// # Safety
/// SIZE must be correct, as it is used to calculate register offsets.
pub unsafe trait Span: Copy {
    type Address: Address;
    /// Size this register span occupies in the address space. Depends on the bus.
    const SIZE: usize;

    /// Constructs an accessor for a register span.
    /// # Safety
    /// 1. `address` must point to register(s) on the bus corresponding to `Self::Address`.
    /// 2. The register(s)' definition (as provided to the
    ///    [`register_map`](crate::register_map) macro) must correctly describe the pointed-to
    ///    register(s).
    /// 3. The returned register span accessor must not be used in a way that causes data races.
    ///    The exact requirements depend on the hardware, but it's usually best to access a
    ///    register span from only one thread at a time.
    // The usual name for this constructor would be `new`. However, `const` is not supported in
    // traits, so the `const new` function for the register accessor types is an inherent method.
    // The `clippy::same_name_method` lint triggers on the redundant `new` functions, so to make
    // this work in projects that forbid `same_name_method` we use a different name instead.
    unsafe fn with_addr(address: Self::Address) -> Self;

    /// Type of this register with its address wrapped in BorrowedAddress.
    type Borrowed<'b>: Span<Address = BorrowedAddress<'b, Self::Address>>;
}

/// An Address with a lifetime attached to it. Returned by
/// [`RegisterSender::borrow`].
#[derive(Clone, Copy)]
pub struct BorrowedAddress<'b, A: Address> {
    address: A,
    // Makes BorrowedAddress covariant with respect to 'b and neither Send nor
    // Sync.
    _phantom: PhantomData<&'b *mut ()>,
}

impl<A: Address> BorrowedAddress<'_, A> {
    /// Constructs a new BorrowedAddress. Note that in general, BorrowedAddress
    /// should be constructed by using [`RegisterSender`], but you can use this
    /// to build your own RegisterSender-like abstraction.
    pub const fn new(address: A) -> Self {
        Self {
            address,
            _phantom: PhantomData,
        }
    }

    /// Returns the inner address.
    pub fn address(self) -> A {
        self.address
    }
}

impl<A: Address> Address for BorrowedAddress<'_, A> {
    type Bus = A::Bus;

    unsafe fn byte_add(self, offset: usize) -> Self {
        Self {
            // Safety: This is the same Address as A, even though it is a
            // distinct type. Therefore, the caller of this function already
            // guaranteed that self.address is the correct type, and promised
            // that adding `offset` will remain within the register span.
            address: unsafe { self.address.byte_add(offset) },
            _phantom: PhantomData,
        }
    }
}

/// A utility for sharing a register span between threads.
///
/// Unlike the register accessor types, this implements [`Send`], so it can be moved between
/// threads (using something like a channel or mutex). To access the register span, call
/// [`borrow`](RegisterSender::borrow) to get a temporary handle to the register span.
///
/// Note that an address type can choose whether RegisterSender works with it by
/// deciding whether to implement Send.
pub struct RegisterSender<R: Span>
where
    R::Address: Send,
{
    address: R::Address,
    // Makes RegisterSender !Sync (we have a unsafe Send impl to make it Send despite this bound).
    _phantom: PhantomData<*mut ()>,
}

// Safety: RegisterSender is not Copy or Sync, so only one thread can have an active borrow at a
// time. That means the hierarchy of register accessor types can only be accessed from one thread
// at a time.
unsafe impl<R: Span> Send for RegisterSender<R> where R::Address: Send {}

impl<R: Span> RegisterSender<R>
where
    R::Address: Send,
{
    /// Constructs a new RegisterSender for the given register span.
    /// # Safety
    /// 1. `address` must point to register(s) on the bus corresponding to `Self::Address`.
    /// 2. The register(s)' definition (as provided to the
    ///    [`register_map`](crate::register_map) macro) must correctly describe the pointed-to
    ///    register(s).
    /// 3. Nothing other than handles returned by [`borrow`](Self::borrow) (and handles derived
    ///    from them) may be used to access this register span.
    pub unsafe fn new(address: R::Address) -> Self {
        Self {
            address,
            _phantom: PhantomData,
        }
    }

    /// Borrows this `RegisterSender`, returning a handle that can be used to access the
    /// register(s) it points to. Because the returned handle borrows this `RegisterSender`, the
    /// returned handles must be dropped before the `RegisterSender` can be sent to another thread.
    pub fn borrow(&self) -> R::Borrowed<'_> {
        let borrowed = BorrowedAddress::new(self.address);
        // Safety: All of the requirements for Span::with_addr() were met by the caller when they
        // called `RegisterSender::new`.
        unsafe { R::Borrowed::with_addr(borrowed) }
    }
}
