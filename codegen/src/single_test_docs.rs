// Licensed under the Apache License, Version 2.0 or the MIT License.
// SPDX-License-Identifier: Apache-2.0 OR MIT
// Copyright Tock Contributors 2026.
// Copyright Better Bytes 2026.

//! These test cases verify that:
//!
//! 1. Doc comments that should be copied from the input are copied correctly.
//! 2. Generated doc comments are correct.

use crate::{Env::ProcMacro, register_map, test_util::assert_tokens_eq};
use quote::quote;

#[test]
fn scalar_definition() {
    let input = quote! {
        ::tock_registers
        #![buses(Mmio32, Mmio64)]
        /// Doc comment A
        /// Doc comment B
        pub foo: u8 { Read, Write },
    };
    let expected = quote! {
        /// Doc comment A
        /// Doc comment B
        pub mod foo {
            use super::*;
            /// Trait representing this register's operations. Driver code can use this trait to work
            /// with both real hardware and fake implementations of the register (for unit testing).
            pub trait Interface: ::tock_registers::Register<DataType = u8> + Read + Write {}
            /// Buses supported by this register.
            pub trait Bus: ::tock_registers::Bus<<u8 as ::tock_registers::DataType>::Value>
                + sealed::Bus { const SIZE: usize = Self::PADDED_SIZE; }
            impl Bus for Mmio32 {}
            impl Bus for Mmio64 {}
            impl sealed::Bus for Mmio32 {}
            impl sealed::Bus for Mmio64 {}
            mod sealed { pub trait Bus {} }
            /// Struct that implements [Interface] for use with the real hardware.
            #[derive(Clone)] pub struct Real<A: ::tock_registers::Address<Bus: Bus>> {
                address: A,
                _phantom: ::tock_registers::internal::RealPhantom,
            }
            impl<A: ::tock_registers::Address<Bus: Bus>> Real<A> {
                /// Constructs an accessor for this register or register block.
                /// # Safety
                /// 1. `address` must point to register(s) on the bus corresponding to
                ///    `A::Bus`.
                /// 2. The register(s)' definition (as provided to the
                ///    `tock_registers::register_map!` macro) must correctly
                ///    describe the pointed-to register(s).
                /// 3. The returned register accessor must not be used in a way that
                ///    causes data races. The exact requirements depend on the hardware,
                ///    but it's usually best to access a register from only one thread
                ///    at a time.
                pub const unsafe fn new(address: A) -> Self {
                    Self { address, _phantom: ::tock_registers::internal::RealPhantom::new() }
                }
            }
            impl<A: ::tock_registers::Address<Bus: Bus>>
                ::tock_registers::internal::core::marker::Copy for Real<A> {}
            unsafe impl<A: ::tock_registers::Address<Bus: Bus>> ::tock_registers::Span for Real<A> {
                type Address = A;
                const SIZE: usize = <A::Bus as
                    ::tock_registers::Bus<<u8 as ::tock_registers::DataType>::Value>>::PADDED_SIZE;
                unsafe fn with_addr(address: A) -> Self {
                    Self { address, _phantom: ::tock_registers::internal::RealPhantom::new() }
                }
                type Borrowed<'a> = Real<::tock_registers::BorrowedAddress<'a, A>>;
            }
            impl<A: ::tock_registers::Address<Bus: Bus>> ::tock_registers::Register for Real<A>
                { type DataType = u8; }
            Read!(real_impl, Real, u8,,);
            Write!(real_impl, Real, u8,,);
            impl<A: ::tock_registers::Address<Bus: Bus>> Interface for Real<A> where
                Self: ::tock_registers::Register<DataType = u8> + Read + Write {}
        }
    };
    assert_tokens_eq(register_map(input, ProcMacro).unwrap(), expected);
}

#[test]
fn array_definition() {
    let input = quote! {
        ::tock_registers
        #![buses(Mmio32, Mmio64)]
        /// Doc comment A
        /// Doc comment B
        pub foo: [u8; 2] { Read, Write }
    };
    let expected = quote! {
        /// Doc comment A
        /// Doc comment B
        pub mod foo {
            use super::*;
            /// Trait representing this register's operations. Driver code can use this trait to work
            /// with both real hardware and fake implementations of the register (for unit testing).
            pub trait Interface: ::tock_registers::RegisterArray<Len,
                Element: ::tock_registers::Register<DataType = u8> + Read + Write> {}
            pub enum Len {}
            impl ::tock_registers::array::Len for Len { const LEN: usize = 2; }
            /// Buses supported by this register.
            pub trait Bus: ::tock_registers::Bus<<u8 as ::tock_registers::DataType>::Value>
                + sealed::Bus { const SIZE: usize = Self::PADDED_SIZE * 2; }
            impl Bus for Mmio32 {}
            impl Bus for Mmio64 {}
            impl sealed::Bus for Mmio32 {}
            impl sealed::Bus for Mmio64 {}
            mod sealed { pub trait Bus {} }
            /// Implementation of an element of this register array for use with real hardware.
            /// This implements the tock_registers::Register trait as well as any operation traits
            /// specified in the register definition.
            #[derive(Clone)] pub struct Element<A: ::tock_registers::Address<Bus: Bus>> {
                address: A,
                _phantom: ::tock_registers::internal::RealPhantom,
            }
            impl<A: ::tock_registers::Address<Bus: Bus>> Element<A> {
                /// Constructs an accessor for this register or register block.
                /// # Safety
                /// 1. `address` must point to register(s) on the bus corresponding to
                ///    `A::Bus`.
                /// 2. The register(s)' definition (as provided to the
                ///    `tock_registers::register_map!` macro) must correctly
                ///    describe the pointed-to register(s).
                /// 3. The returned register accessor must not be used in a way that
                ///    causes data races. The exact requirements depend on the hardware,
                ///    but it's usually best to access a register from only one thread
                ///    at a time.
                pub const unsafe fn new(address: A) -> Self {
                    Self { address, _phantom: ::tock_registers::internal::RealPhantom::new() }
                }
            }
            impl<A: ::tock_registers::Address<Bus: Bus>>
                ::tock_registers::internal::core::marker::Copy for Element<A> {}
            unsafe impl<A: ::tock_registers::Address<Bus: Bus>> ::tock_registers::Span
                for Element<A> {
                type Address = A;
                const SIZE: usize = <A::Bus as
                    ::tock_registers::Bus<<u8 as ::tock_registers::DataType>::Value>>::PADDED_SIZE;
                unsafe fn with_addr(address: A) -> Self {
                    Self { address, _phantom: ::tock_registers::internal::RealPhantom::new() }
                }
                type Borrowed<'a> = Element<::tock_registers::BorrowedAddress<'a, A>>;
            }
            impl<A: ::tock_registers::Address<Bus: Bus>> ::tock_registers::Register for Element<A>
                { type DataType = u8; }
            Read!(real_impl, Element, u8,,);
            Write!(real_impl, Element, u8,,);
            /// Implementation of [Interface] for use with real hardware.
            pub type Real<A> = ::tock_registers::RealRegisterArray<Element<A>, Len>;
            impl<A: ::tock_registers::Address<Bus: Bus>> Interface for Real<A> where
                Element<A>: ::tock_registers::Register<DataType = u8> + Read + Write {}
        }
    };
    assert_tokens_eq(register_map(input, ProcMacro).unwrap(), expected);
}

#[test]
fn scalar_reference() {
    let input = quote! {
        ::tock_registers
        #![buses(Mmio32, Mmio64)]
        /// Doc comment A
        /// Doc comment B
        pub foo: status,
    };
    let expected = quote! {
        /// Doc comment A
        /// Doc comment B
        pub mod foo {
            use super::*;
            /// Trait representing this register's operations. Driver code can use this trait to work
            /// with both real hardware and fake implementations of the register (for unit testing).
            pub trait Interface: status::Interface {}
            /// Buses supported by this register.
            pub trait Bus: status::Bus + sealed::Bus
                { const SIZE: usize = <Self as status::Bus>::SIZE; }
            impl Bus for Mmio32 {}
            impl Bus for Mmio64 {}
            impl sealed::Bus for Mmio32 {}
            impl sealed::Bus for Mmio64 {}
            mod sealed { pub trait Bus {} }
            /// Implementation of [Interface] for use with real hardware.
            pub type Real<A> = status::Real<A>;
            impl<A: ::tock_registers::Address<Bus: Bus>> Interface for Real<A>
                where Self: status::Interface {}
        }
    };
    assert_tokens_eq(register_map(input, ProcMacro).unwrap(), expected);
}

#[test]
fn array_reference() {
    let input = quote! {
        ::tock_registers
        #![buses(Mmio32, Mmio64)]
        /// Doc comment A
        /// Doc comment B
        pub foo: [[status; 2]; 3],
    };
    let expected = quote! {
        /// Doc comment A
        /// Doc comment B
        pub mod foo {
            use super::*;
            /// Trait representing this register's operations. Driver code can use this trait to work
            /// with both real hardware and fake implementations of the register (for unit testing).
            pub trait Interface: ::tock_registers::RegisterArray<Len<1usize>,
                Element: ::tock_registers::RegisterArray<Len<0usize>, Element: status::Interface>
            > {}
            pub enum Len<const N: usize> {}
            impl ::tock_registers::array::Len for Len<0usize> { const LEN: usize = 2; }
            impl ::tock_registers::array::Len for Len<1usize> { const LEN: usize = 3; }
            /// Buses supported by this register.
            pub trait Bus: status::Bus + sealed::Bus
                { const SIZE: usize = <Self as status::Bus>::SIZE * 2 * 3; }
            impl Bus for Mmio32 {}
            impl Bus for Mmio64 {}
            impl sealed::Bus for Mmio32 {}
            impl sealed::Bus for Mmio64 {}
            mod sealed { pub trait Bus {} }
            /// Implementation of [Interface] for use with real hardware.
            pub type Real<A> = ::tock_registers::RealRegisterArray<
                ::tock_registers::RealRegisterArray<status::Real<A>, Len<0usize> >, Len<1usize> >;
            impl<A: ::tock_registers::Address<Bus: Bus>> Interface for Real<A>
                where status::Real<A>: status::Interface {}
        }
    };
    assert_tokens_eq(register_map(input, ProcMacro).unwrap(), expected);
}
