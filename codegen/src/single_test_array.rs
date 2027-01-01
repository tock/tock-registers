// Licensed under the Apache License, Version 2.0 or the MIT License.
// SPDX-License-Identifier: Apache-2.0 OR MIT
// Copyright Tock Contributors 2026.
// Copyright Better Bytes 2026.

use crate::single::{
    bus_doc_comment, interface_doc_comment, real_alias_doc_comment, struct_doc_comment,
};
use crate::{Env::ProcMacro, new_doc_comment, register_map, test_util::assert_tokens_eq};
use quote::quote;

/// This serves two purposes: it tests the code generation of single flat (non-nested) array
/// register definitions, and also documents (via comments) some of the trickier parts of the
/// generated code.
#[test]
fn flat_array_definition_example() {
    let input = quote! {
        ::tock_registers
        #[buses(Mmio32, Mmio64)]
        pub foo: [u8; 2] { Read, Write }
    };
    let interface_comment = interface_doc_comment();
    let bus_comment = bus_doc_comment();
    let struct_comment = struct_doc_comment(false);
    let new_comment = new_doc_comment();
    let real_alias_comment = real_alias_doc_comment();
    let expected = quote! {
        pub mod foo {
            use super::*;
            // For arrays, we wrap the element's operations in a RegisterArray<> trait.
            #interface_comment pub trait Interface: ::tock_registers::RegisterArray<Len,
                Element: ::tock_registers::Register<DataType = u8> + Read + Write> {}
            // For flat arrays, Len does not need to be generic.
            pub enum Len {}
            impl ::tock_registers::array::Len for Len { const LEN: usize = 2; }
            #bus_comment pub trait Bus: ::tock_registers::Bus<<u8 as ::tock_registers::DataType>
                ::Value> + sealed::Bus { const SIZE: usize = Self::PADDED_SIZE * 2; }
            impl Bus for Mmio32 {}
            impl Bus for Mmio64 {}
            impl sealed::Bus for Mmio32 {}
            impl sealed::Bus for Mmio64 {}
            mod sealed { pub trait Bus {} }
            #struct_comment #[derive(Clone)]
            pub struct Element<A: ::tock_registers::Address<Bus: Bus>> {
                address: A,
                _phantom: ::tock_registers::internal::RealPhantom,
            }
            impl<A: ::tock_registers::Address<Bus: Bus>> Element<A> {
                #new_comment pub const unsafe fn new(address: A) -> Self {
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
            #real_alias_comment
            pub type Real<A> = ::tock_registers::RealRegisterArray<Element<A>, Len>;
            impl<A: ::tock_registers::Address<Bus: Bus>> Interface for Real<A> where
                // Rust DOES understand that RealRegisterArray<> implements RegisterArray<>, so we
                // don't need to fully copy Interface's bounds list here. However, we do need to
                // copy the bounds on the innermost element type, for the same reasons as for
                // scalar registers.
                Element<A>: ::tock_registers::Register<DataType = u8> + Read + Write {}
        }
    };
    assert_tokens_eq(register_map(input, ProcMacro).unwrap(), expected);
}

/// This serves two purposes: it tests the code generation of single nested array register
/// definitions, and also documents (via comments) some of the trickier parts of the generated
/// code.
#[test]
fn nested_array_definition_example() {
    let input = quote! {
        ::tock_registers
        #[buses(Mmio32, Mmio64)]
        pub foo: [[u8; 2]; 3] { Read, Write }
    };
    let interface_comment = interface_doc_comment();
    let bus_comment = bus_doc_comment();
    let struct_comment = struct_doc_comment(false);
    let new_comment = new_doc_comment();
    let real_alias_comment = real_alias_doc_comment();
    let expected = quote! {
        pub mod foo {
            use super::*;
            // When arrays are nested, the RegisterArray traits are nested as well.
            #interface_comment pub trait Interface: ::tock_registers::RegisterArray<Len<1usize>,
                Element: ::tock_registers::RegisterArray<Len<0usize>,
                    Element: ::tock_registers::Register<DataType = u8> + Read + Write
                >
            > {}
            // For nested arrays, Len is generic. Len<0> is the innermost array's length, and the
            // highest-N Len is the outermost array's length.
            pub enum Len<const N: usize> {}
            impl ::tock_registers::array::Len for Len<0usize> { const LEN: usize = 2; }
            impl ::tock_registers::array::Len for Len<1usize> { const LEN: usize = 3; }
            #bus_comment pub trait Bus: ::tock_registers::Bus<<u8 as ::tock_registers::DataType>
                ::Value> + sealed::Bus { const SIZE: usize = Self::PADDED_SIZE * 2 * 3; }
            impl Bus for Mmio32 {}
            impl Bus for Mmio64 {}
            impl sealed::Bus for Mmio32 {}
            impl sealed::Bus for Mmio64 {}
            mod sealed { pub trait Bus {} }
            #struct_comment #[derive(Clone)]
            pub struct Element<A: ::tock_registers::Address<Bus: Bus>> {
                address: A,
                _phantom: ::tock_registers::internal::RealPhantom,
            }
            impl<A: ::tock_registers::Address<Bus: Bus>> Element<A> {
                #new_comment pub const unsafe fn new(address: A) -> Self {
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
            #real_alias_comment pub type Real<A> = ::tock_registers::RealRegisterArray<
                ::tock_registers::RealRegisterArray<Element<A>, Len<0usize> >, Len<1usize> >;
            impl<A: ::tock_registers::Address<Bus: Bus>> Interface for Real<A> where
                Element<A>: ::tock_registers::Register<DataType = u8> + Read + Write {}
        }
    };
    assert_tokens_eq(register_map(input, ProcMacro).unwrap(), expected);
}

/// This serves two purposes: it tests the code generation of single flat array register
/// references, and also documents (via comments) some of the trickier parts of the generated code.
#[test]
fn flat_array_reference_example() {
    let input = quote! {
        ::tock_registers
        #[buses(Mmio32, Mmio64)]
        pub foo: [status; 2],
    };
    let interface_comment = interface_doc_comment();
    let bus_comment = bus_doc_comment();
    let real_alias_comment = real_alias_doc_comment();
    let expected = quote! {
        pub mod foo {
            use super::*;
            #interface_comment pub trait Interface:
                ::tock_registers::RegisterArray<Len, Element: status::Interface> {}
            pub enum Len {}
            impl ::tock_registers::array::Len for Len { const LEN: usize = 2; }
            #bus_comment pub trait Bus: status::Bus + sealed::Bus
                { const SIZE: usize = <Self as status::Bus>::SIZE * 2; }
            impl Bus for Mmio32 {}
            impl Bus for Mmio64 {}
            impl sealed::Bus for Mmio32 {}
            impl sealed::Bus for Mmio64 {}
            mod sealed { pub trait Bus {} }
            #real_alias_comment
            pub type Real<A> = ::tock_registers::RealRegisterArray<status::Real<A>, Len>;
            impl<A: ::tock_registers::Address<Bus: Bus>> Interface for Real<A>
                where status::Real<A>: status::Interface {}
        }
    };
    assert_tokens_eq(register_map(input, ProcMacro).unwrap(), expected);
}

/// This serves two purposes: it tests the code generation of single nested array register
/// references, and also documents (via comments) some of the trickier parts of the generated code.
#[test]
fn nested_array_reference_example() {
    let input = quote! {
        ::tock_registers
        #[buses(Mmio32, Mmio64)]
        pub foo: [[status; 2]; 3],
    };
    let interface_comment = interface_doc_comment();
    let bus_comment = bus_doc_comment();
    let real_alias_comment = real_alias_doc_comment();
    let expected = quote! {
        pub mod foo {
            use super::*;
            #interface_comment pub trait Interface: ::tock_registers::RegisterArray<Len<1usize>,
                Element: ::tock_registers::RegisterArray<Len<0usize>, Element: status::Interface>
            > {}
            pub enum Len<const N: usize> {}
            impl ::tock_registers::array::Len for Len<0usize> { const LEN: usize = 2; }
            impl ::tock_registers::array::Len for Len<1usize> { const LEN: usize = 3; }
            #bus_comment pub trait Bus: status::Bus + sealed::Bus
                { const SIZE: usize = <Self as status::Bus>::SIZE * 2 * 3; }
            impl Bus for Mmio32 {}
            impl Bus for Mmio64 {}
            impl sealed::Bus for Mmio32 {}
            impl sealed::Bus for Mmio64 {}
            mod sealed { pub trait Bus {} }
            #real_alias_comment pub type Real<A> = ::tock_registers::RealRegisterArray<
                ::tock_registers::RealRegisterArray<status::Real<A>, Len<0usize> >, Len<1usize> >;
            impl<A: ::tock_registers::Address<Bus: Bus>> Interface for Real<A>
                where status::Real<A>: status::Interface {}
        }
    };
    assert_tokens_eq(register_map(input, ProcMacro).unwrap(), expected);
}
