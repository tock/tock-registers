// Licensed under the Apache License, Version 2.0 or the MIT License.
// SPDX-License-Identifier: Apache-2.0 OR MIT
// Copyright Tock Contributors 2022.
// Copyright Better Bytes 2026.

#[cfg(feature = "register_types")]
use crate::{Address, BorrowedAddress, Bus};
use crate::{DataType, LocalRegisterCopy, Read, Register, UIntLike, fields::FieldValue};

/// A register that can be written.
pub trait Write: Register {
    /// Set the raw register value
    fn set(self, value: <Self::DataType as DataType>::Value);

    /// Write the value of one or more fields, overwriting the other fields with zero.
    fn write(
        &self,
        field: FieldValue<
            <Self::DataType as DataType>::Value,
            <Self::DataType as DataType>::LongName,
        >,
    ) where
        <Self::DataType as DataType>::Value: UIntLike,
    {
        self.set(field.value);
    }

    /// Write the value of one or more fields, leaving the other fields unchanged.
    fn modify(
        &self,
        field: FieldValue<
            <Self::DataType as DataType>::Value,
            <Self::DataType as DataType>::LongName,
        >,
    ) where
        Self: Read,
        <Self::DataType as DataType>::Value: UIntLike,
    {
        self.set(field.modify(self.get()));
    }

    /// Write the value of one or more fields, maintaining the value of
    /// unchanged fields via a provided original value, rather than a register
    /// read.
    fn modify_no_read(
        &self,
        original: LocalRegisterCopy<
            <Self::DataType as DataType>::Value,
            <Self::DataType as DataType>::LongName,
        >,
        field: FieldValue<
            <Self::DataType as DataType>::Value,
            <Self::DataType as DataType>::LongName,
        >,
    ) where
        <Self::DataType as DataType>::Value: UIntLike,
    {
        self.set(field.modify(original.get()));
    }
}

/// An Address that can support Write implementations with DataType `T`.
///
/// Other crates (e.g. LiteX registers) can implement this on their own
/// addresses so that Write works with them as well.
#[cfg(feature = "register_types")]
pub trait AddressWrite<T>: Address<Bus: Bus<T>> {
    /// # Safety
    /// There must be a writable register of type T at `self`, and if the
    /// register itself has safety invariants the caller must satisfy those. The
    /// caller is responsible for avoiding data races.
    unsafe fn write(self, value: T);
}

#[cfg(feature = "register_types")]
impl<T, A: AddressWrite<T>> AddressWrite<T> for BorrowedAddress<'_, A> {
    unsafe fn write(self, value: T) {
        // Safety: We are the same Address as A, so the caller has already
        // satisfied all the requirements of write.
        unsafe { self.address().write(value) }
    }
}

/// The macro that goes along with the Write trait. We don't expect this macro to be used by
/// tock_register's users, instead it is invoked by the generated code.
#[cfg(feature = "register_types")]
#[doc(hidden)]
#[macro_export]
macro_rules! Write {
    // Provides a real implementation of the trait. The trailing $rest argument is for future
    // compatibility: it allows the procedural macro to pass additional arguments in the future
    // without breaking compatibility with this implementation of Write!.
    (real_impl, $name:ident, $datatype:ty, $($rest:tt)*) => {
        impl<
            A: $crate::Address<Bus: Bus>
                + $crate::AddressWrite<<$datatype as $crate::DataType>::Value>,
        > $crate::Write for $name<A>
        {
            fn set(self, value: <$datatype as $crate::DataType>::Value) {
                // Safety: The caller assured this register accessor points at a
                // register on A::Bus with value type $datatype::Value that is
                // safe to write. The code that constructed `self` guaranteed
                // that they would avoid data races (precondition of Self::new).
                unsafe { self.address.write(value) }
            }
        }
    };
    // Catch-all case that emits nothing if register_map! invokes it with an unknown first
    // argument. This is so that we can add new functionality into the operations traits without
    // breaking backwards compatibility (though registers! would need to be compatible with this
    // do-nothing block).
    ($($unknown:tt)*) => {};
}
