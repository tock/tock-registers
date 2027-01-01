// Licensed under the Apache License, Version 2.0 or the MIT License.
// SPDX-License-Identifier: Apache-2.0 OR MIT
// Copyright Tock Contributors 2026.
// Copyright Better Bytes 2026.

use crate::single::{
    bus_doc_comment, interface_doc_comment, real_alias_doc_comment, struct_doc_comment,
};
use crate::{Env::External, new_doc_comment, register_map, test_util::assert_tokens_eq};
use quote::quote;

/// This serves two purposes: it tests the code generation of single scalar register definitions,
/// and also documents (via comments) some of the trickier parts of the generated code.
#[test]
fn scalar_definition_example() {
    let input = quote! {
        ::tock_registers
        #[buses(Mmio32, Mmio64)]
        pub foo: u8 { Read, Write },
    };
    let interface_comment = interface_doc_comment();
    let bus_comment = bus_doc_comment();
    let struct_comment = struct_doc_comment(true);
    let new_comment = new_doc_comment();
    let expected = quote! {
        pub mod foo {
            #![allow(dead_code)] use super::*;
            #interface_comment
            pub trait Interface: ::tock_registers::Register<DataType = u8> + Read + Write {}
            #bus_comment pub trait Bus:
                // Bus needs this bound so that the Span impl for Real<B> can
                // access PADDED_SIZE.
                ::tock_registers::Bus<<u8 as ::tock_registers::DataType>::Value>
                + sealed::Bus { const SIZE: usize = Self::PADDED_SIZE; }
            impl Bus for Mmio32 {}
            impl Bus for Mmio64 {}
            impl sealed::Bus for Mmio32 {}
            impl sealed::Bus for Mmio64 {}
            mod sealed { pub trait Bus {} }
            #struct_comment #[derive(Clone)]
            pub struct Real<A: ::tock_registers::Address<Bus: Bus>> {
                address: A,
                _phantom: ::tock_registers::internal::RealPhantom,
            }
            impl<A: ::tock_registers::Address<Bus: Bus>> Real<A> {
                #new_comment pub const unsafe fn new(address: A) -> Self {
                    Self { address, _phantom: ::tock_registers::internal::RealPhantom::new() }
                }
            }
            // We could just use `#[derive(Copy)]` on `Real`, but that generates more-complex code
            // than necessary (it has unnecessary trait bounds). Instead, this macro emits the Copy
            // impl directly.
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
            impl<A: ::tock_registers::Address<Bus: Bus>> ::tock_registers::Register for Real<A> {
                type DataType = u8;
            }
            Read!(real_impl, Real, u8,,);
            Write!(real_impl, Real, u8,,);
            impl<A: ::tock_registers::Address<Bus: Bus>> Interface for Real<A> where
                // Rust understands that Real<A> always implements Register, but it does not
                // understand that Register::DataType is always u8. Therefore we have to add this
                // bound, to match the bounds on the `Interface` trait definition.
                Self: ::tock_registers::Register<DataType = u8>
                // Rust doesn't know that every Address impl is
                // AddressRead/AddressWrite so it doesn't know that Real<> is
                // Read/Write. Therefore we have to bound Read + Write here to
                // match Interface's definition.
                + Read + Write {}
        }
    };
    assert_tokens_eq(register_map(input, External).unwrap(), expected);
}

/// This serves two purposes: it tests the code generation of single scalar register references,
/// and also documents (via comments) some of the trickier parts of the generated code.
#[test]
fn scalar_reference_example() {
    let input = quote! {
        ::tock_registers
        #[buses(Mmio32, Mmio64)]
        pub foo: status,
    };
    let interface_comment = interface_doc_comment();
    let bus_comment = bus_doc_comment();
    let real_alias_comment = real_alias_doc_comment();
    let expected = quote! {
        pub mod foo {
            #![allow(dead_code)] use super::*;
            #interface_comment pub trait Interface: status::Interface {}
            #bus_comment pub trait Bus: status::Bus + sealed::Bus
                { const SIZE: usize = <Self as status::Bus>::SIZE; }
            impl Bus for Mmio32 {}
            impl Bus for Mmio64 {}
            impl sealed::Bus for Mmio32 {}
            impl sealed::Bus for Mmio64 {}
            mod sealed { pub trait Bus {} }
            #real_alias_comment pub type Real<A> = status::Real<A>;
            impl<A: ::tock_registers::Address<Bus: Bus>> Interface for Real<A> where
                // Similar to definitions, without this bound Rust does not understand that every
                // Address implements AddressRead/AddressWrite as needed.
                Self: status::Interface {}
        }
    };
    assert_tokens_eq(register_map(input, External).unwrap(), expected);
}

/// Verifies that generic arguments on operations are correctly copied to the output (they need to
/// be split off the operation path for the operation macro invocation).
#[test]
fn generic_operation() {
    let input = quote! {
        ::tock_registers
        #[buses(Mmio32)]
        foo: u8 { Dance<Waltz> },
    };
    let interface_comment = interface_doc_comment();
    let bus_comment = bus_doc_comment();
    let struct_comment = struct_doc_comment(true);
    let new_comment = new_doc_comment();
    let expected = quote! {
        mod foo {
            #![allow(dead_code)] use super::*;
            #interface_comment
            pub trait Interface: ::tock_registers::Register<DataType = u8> + Dance<Waltz> {}
            #bus_comment
            pub trait Bus: ::tock_registers::Bus<<u8 as ::tock_registers::DataType>::Value> +
                sealed::Bus { const SIZE: usize = Self::PADDED_SIZE; }
            impl Bus for Mmio32 {}
            impl sealed::Bus for Mmio32 {}
            mod sealed { pub trait Bus {} }
            #struct_comment #[derive(Clone)]
            pub struct Real<A: ::tock_registers::Address<Bus: Bus>> {
                address: A,
                _phantom: ::tock_registers::internal::RealPhantom,
            }
            impl<A: ::tock_registers::Address<Bus: Bus>> Real<A> {
                #new_comment pub const unsafe fn new(address: A) -> Self {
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
            // Since macros cannot accept generic arguments, the generics are instead detached
            // from the operation path and moved into an argument of the macro invocation.
            Dance!(real_impl, Real, u8, <Waltz>,);
            impl<A: ::tock_registers::Address<Bus: Bus>> Interface for Real<A> where
                Self: ::tock_registers::Register<DataType = u8> + Dance<Waltz> {}
        }
    };
    assert_tokens_eq(register_map(input, External).unwrap(), expected);
}
