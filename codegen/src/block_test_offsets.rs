// Licensed under the Apache License, Version 2.0 or the MIT License.
// SPDX-License-Identifier: Apache-2.0 OR MIT
// Copyright Tock Contributors 2026.
// Copyright Better Bytes 2026.

use crate::block::{
    bus_doc_comment, field_struct_doc_comment, interface_doc_comment, lengths_doc_comment,
    real_doc_comment,
};
use crate::{Env::ProcMacro, new_doc_comment, register_map, test_util::assert_tokens_eq};
use quote::quote;
use syn::parse_quote;

#[test]
fn offsets() {
    let input = quote! {
        ::tock_registers
        #[buses(Mmio32, Mmio64)]
        pub foo {
            0 => variable_size: usize { Read },
            [4, 8] => size_variable_pos: u32 { Read },
            #[aliased]
            6 => aliased: u16 { Read },
            [8, 12] => _: [4, 0],
            12 => fixed_pos: u32 { Read },
            16 => _,
            [20, 24] => padded_pos: u8 { Read },
            // This pattern of inferred-size padding followed by explicit-size padding is weird and
            // probably won't be used in practice, but it allows for the total size of the block to
            // be specified without having to specify the size of the trailing padding.
            [21, 25] => _,
            [24, 32] => _: 0,
        }
    };
    let interface_comment = interface_doc_comment();
    let lengths_comment = lengths_doc_comment();
    let bus_comment = bus_doc_comment();
    let real_comment = real_doc_comment();
    let new_comment = new_doc_comment();
    let variable_size_comment = field_struct_doc_comment(&parse_quote![variable_size]);
    let size_variable_pos_comment = field_struct_doc_comment(&parse_quote![size_variable_pos]);
    let aliased_comment = field_struct_doc_comment(&parse_quote![aliased]);
    let fixed_pos_comment = field_struct_doc_comment(&parse_quote![fixed_pos]);
    let padded_pos_comment = field_struct_doc_comment(&parse_quote![padded_pos]);
    let expected = quote! {
        pub mod foo {
            #![allow(non_camel_case_types)]
            use super::*;
            #interface_comment pub trait Interface {
                type variable_size<'s>:
                    ::tock_registers::Register<DataType = usize> + Read where Self: 's;
                fn variable_size(&self) -> Self::variable_size<'_>;
                type size_variable_pos<'s>:
                    ::tock_registers::Register<DataType = u32> + Read where Self: 's;
                fn size_variable_pos(&self) -> Self::size_variable_pos<'_>;
                type aliased<'s>: ::tock_registers::Register<DataType = u16> + Read where Self: 's;
                fn aliased(&self) -> Self::aliased<'_>;
                type fixed_pos<'s>:
                    ::tock_registers::Register<DataType = u32> + Read where Self: 's;
                fn fixed_pos(&self) -> Self::fixed_pos<'_>;
                type padded_pos<'s>:
                    ::tock_registers::Register<DataType = u8> + Read where Self: 's;
                fn padded_pos(&self) -> Self::padded_pos<'_>;
            }
            impl<T: ::tock_registers::internal::core::ops::Deref<Target: Interface>> Interface for T
            {
                type variable_size<'s> = <T::Target as Interface>::variable_size<'s> where Self: 's;
                fn variable_size(&self) -> Self::variable_size<'_> { self.deref().variable_size() }
                type size_variable_pos<'s> =
                    <T::Target as Interface>::size_variable_pos<'s> where Self: 's;
                fn size_variable_pos(&self) -> Self::size_variable_pos<'_>
                    { self.deref().size_variable_pos() }
                type aliased<'s> = <T::Target as Interface>::aliased<'s> where Self: 's;
                fn aliased(&self) -> Self::aliased<'_> { self.deref().aliased() }
                type fixed_pos<'s> = <T::Target as Interface>::fixed_pos<'s> where Self: 's;
                fn fixed_pos(&self) -> Self::fixed_pos<'_> { self.deref().fixed_pos() }
                type padded_pos<'s> = <T::Target as Interface>::padded_pos<'s> where Self: 's;
                fn padded_pos(&self) -> Self::padded_pos<'_> { self.deref().padded_pos() }
            }
            #lengths_comment pub mod lengths {}
            #bus_comment #[allow(clippy::trait_duplication_in_bounds)]
            pub trait Bus: ::tock_registers::Bus<<usize as ::tock_registers::DataType>::Value> +
                ::tock_registers::Bus<<u32 as ::tock_registers::DataType>::Value> +
                ::tock_registers::Bus<<u16 as ::tock_registers::DataType>::Value> +
                ::tock_registers::Bus<<u32 as ::tock_registers::DataType>::Value> +
                ::tock_registers::Bus<<u8 as ::tock_registers::DataType>::Value> + sealed::Bus
            {
                const SIZE: usize;
                const variable_size_offset: usize = 0;
                const size_variable_pos_offset: usize;
                const aliased_offset: usize = 6;
                const fixed_pos_offset: usize = 12;
                const padded_pos_offset: usize;
            }
            impl Bus for Mmio32 {
                const SIZE: usize = 24 + 0;
                const size_variable_pos_offset: usize = 4;
                const padded_pos_offset: usize = 20;
            }
            impl sealed::Bus for Mmio32 {}
            impl Bus for Mmio64 {
                const SIZE: usize = 32 + 0;
                const size_variable_pos_offset: usize = 8;
                const padded_pos_offset: usize = 24;
            }
            impl sealed::Bus for Mmio64 {}
            const _: () = {
                assert!(0 == ::tock_registers::internal::core::convert::identity(0),
                    "offset mismatch for bus Mmio32");
                assert!(0 == ::tock_registers::internal::core::convert::identity(0),
                    "offset mismatch for bus Mmio64");
                assert!(4 == ::tock_registers::internal::core::convert::identity(0 + <Mmio32 as
                    ::tock_registers::Bus<<usize as ::tock_registers::DataType>::Value>>::
                    PADDED_SIZE), "offset mismatch for bus Mmio32");
                assert!(8 == ::tock_registers::internal::core::convert::identity(0 + <Mmio64 as
                    ::tock_registers::Bus<<usize as ::tock_registers::DataType>::Value>>::
                    PADDED_SIZE), "offset mismatch for bus Mmio64");
                assert!(8 == ::tock_registers::internal::core::convert::identity(4 + <Mmio32 as
                    ::tock_registers::Bus<<u32 as ::tock_registers::DataType>::Value>>::PADDED_SIZE
                    ), "offset mismatch for bus Mmio32");
                assert!(12 == ::tock_registers::internal::core::convert::identity(8 + <Mmio64 as
                    ::tock_registers::Bus<<u32 as ::tock_registers::DataType>::Value>>::PADDED_SIZE
                    ), "offset mismatch for bus Mmio64");
                assert!(12 == ::tock_registers::internal::core::convert::identity(8 + 4),
                    "offset mismatch for bus Mmio32");
                assert!(12 == ::tock_registers::internal::core::convert::identity(12 + 0),
                    "offset mismatch for bus Mmio64");
                assert!(16 == ::tock_registers::internal::core::convert::identity(12 + <Mmio32 as
                    ::tock_registers::Bus<<u32 as ::tock_registers::DataType>::Value>>::PADDED_SIZE
                    ), "offset mismatch for bus Mmio32");
                assert!(16 == ::tock_registers::internal::core::convert::identity(12 + <Mmio64 as
                    ::tock_registers::Bus<<u32 as ::tock_registers::DataType>::Value>>::PADDED_SIZE
                    ), "offset mismatch for bus Mmio64");
                assert!(21 == ::tock_registers::internal::core::convert::identity(20 + <Mmio32 as
                    ::tock_registers::Bus<<u8 as ::tock_registers::DataType>::Value>>::PADDED_SIZE),
                    "offset mismatch for bus Mmio32");
                assert!(25 == ::tock_registers::internal::core::convert::identity(24 + <Mmio64 as
                    ::tock_registers::Bus<<u8 as ::tock_registers::DataType>::Value>>::PADDED_SIZE),
                    "offset mismatch for bus Mmio64");
            };
            mod sealed { pub trait Bus {} }
            #real_comment #[derive(Clone)] pub struct Real<A: ::tock_registers::Address<Bus: Bus>> {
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
            impl<A: ::tock_registers::Address<Bus: Bus>> Interface for Real<A>
            where
                real_variable_size<A>: ::tock_registers::Register<DataType = usize> + Read,
                real_size_variable_pos<A>: ::tock_registers::Register<DataType = u32> + Read,
                real_aliased<A>: ::tock_registers::Register<DataType = u16> + Read,
                real_fixed_pos<A>: ::tock_registers::Register<DataType = u32> + Read,
                real_padded_pos<A>: ::tock_registers::Register<DataType = u8> + Read,
            {
                type variable_size<'s> = real_variable_size<A> where Self: 's;
                fn variable_size(&self) -> Self::variable_size<'_> {
                    unsafe {
                        Self::variable_size::new(
                            self.address.byte_add(<A::Bus as Bus>::variable_size_offset))
                    }
                }
                type size_variable_pos<'s> = real_size_variable_pos<A> where Self: 's;
                fn size_variable_pos(&self) -> Self::size_variable_pos<'_> {
                    unsafe {
                        Self::size_variable_pos::new(
                            self.address.byte_add(<A::Bus as Bus>::size_variable_pos_offset))
                    }
                }
                type aliased<'s> = real_aliased<A> where Self: 's;
                fn aliased(&self) -> Self::aliased<'_> {
                    unsafe {
                        Self::aliased::new(self.address.byte_add(<A::Bus as Bus>::aliased_offset))
                    }
                }
                type fixed_pos<'s> = real_fixed_pos<A> where Self: 's;
                fn fixed_pos(&self) -> Self::fixed_pos<'_> {
                    unsafe {
                        Self::fixed_pos::new(
                            self.address.byte_add(<A::Bus as Bus>::fixed_pos_offset))
                    }
                }
                type padded_pos<'s> = real_padded_pos<A> where Self: 's;
                fn padded_pos(&self) -> Self::padded_pos<'_> {
                    unsafe {
                        Self::padded_pos::new(
                            self.address.byte_add(<A::Bus as Bus>::padded_pos_offset))
                    }
                }
            }
            unsafe impl<A: ::tock_registers::Address<Bus: Bus>> ::tock_registers::Span for Real<A> {
                type Address = A;
                const SIZE: usize = <A::Bus as Bus>::SIZE;
                unsafe fn with_addr(address: A) -> Self {
                    Self { address, _phantom: ::tock_registers::internal::RealPhantom::new() }
                }
                type Borrowed<'a> = Real<::tock_registers::BorrowedAddress<'a, A>>;
            }
            #variable_size_comment #[derive(Clone)]
            pub struct real_variable_size<A: ::tock_registers::Address<Bus: Bus>> {
                address: A,
                _phantom: ::tock_registers::internal::RealPhantom,
            }
            impl<A: ::tock_registers::Address<Bus: Bus>> real_variable_size<A> {
                #new_comment pub const unsafe fn new(address: A) -> Self {
                    Self { address, _phantom: ::tock_registers::internal::RealPhantom::new() }
                }
            }
            impl<A: ::tock_registers::Address<Bus: Bus>>
                ::tock_registers::internal::core::marker::Copy for real_variable_size<A> {}
            unsafe impl<A: ::tock_registers::Address<Bus: Bus>> ::tock_registers::Span
                for real_variable_size<A> {
                type Address = A;
                const SIZE: usize = <A::Bus as ::tock_registers::Bus
                    <<usize as ::tock_registers::DataType>::Value>>::PADDED_SIZE;
                unsafe fn with_addr(address: A) -> Self {
                    Self { address, _phantom: ::tock_registers::internal::RealPhantom::new() }
                }
                type Borrowed<'a> = real_variable_size<::tock_registers::BorrowedAddress<'a, A>>;
            }
            impl<A: ::tock_registers::Address<Bus: Bus>> ::tock_registers::Register
                for real_variable_size<A> { type DataType = usize; }
            Read!(real_impl, real_variable_size, usize,,);
            #size_variable_pos_comment #[derive(Clone)]
            pub struct real_size_variable_pos<A: ::tock_registers::Address<Bus: Bus>> {
                address: A,
                _phantom: ::tock_registers::internal::RealPhantom,
            }
            impl<A: ::tock_registers::Address<Bus: Bus>> real_size_variable_pos<A> {
                #new_comment pub const unsafe fn new(address: A) -> Self {
                    Self { address, _phantom: ::tock_registers::internal::RealPhantom::new() }
                }
            }
            impl<A: ::tock_registers::Address<Bus: Bus>>
                ::tock_registers::internal::core::marker::Copy for real_size_variable_pos<A> {}
            unsafe impl<A: ::tock_registers::Address<Bus: Bus>> ::tock_registers::Span
                for real_size_variable_pos<A> {
                type Address = A;
                const SIZE: usize = <A::Bus as
                    ::tock_registers::Bus<<u32 as ::tock_registers::DataType>::Value>>::PADDED_SIZE;
                unsafe fn with_addr(address: A) -> Self {
                    Self { address, _phantom: ::tock_registers::internal::RealPhantom::new() }
                }
                type Borrowed<'a> =
                    real_size_variable_pos<::tock_registers::BorrowedAddress<'a, A>>;
            }
            impl<A: ::tock_registers::Address<Bus: Bus>> ::tock_registers::Register
                for real_size_variable_pos<A> { type DataType = u32; }
            Read!(real_impl, real_size_variable_pos, u32,,);
            #aliased_comment #[derive(Clone)]
            pub struct real_aliased<A: ::tock_registers::Address<Bus: Bus>> {
                address: A,
                _phantom: ::tock_registers::internal::RealPhantom,
            }
            impl<A: ::tock_registers::Address<Bus: Bus>> real_aliased<A> {
                #new_comment pub const unsafe fn new(address: A) -> Self {
                    Self { address, _phantom: ::tock_registers::internal::RealPhantom::new() }
                }
            }
            impl<A: ::tock_registers::Address<Bus: Bus>>
                ::tock_registers::internal::core::marker::Copy for real_aliased<A> {}
            unsafe impl<A: ::tock_registers::Address<Bus: Bus>> ::tock_registers::Span
                for real_aliased<A> {
                type Address = A;
                const SIZE: usize = <A::Bus as
                    ::tock_registers::Bus<<u16 as ::tock_registers::DataType>::Value>>::PADDED_SIZE;
                unsafe fn with_addr(address: A) -> Self {
                    Self { address, _phantom: ::tock_registers::internal::RealPhantom::new() }
                }
                type Borrowed<'a> = real_aliased<::tock_registers::BorrowedAddress<'a, A>>;
            }
            impl<A: ::tock_registers::Address<Bus: Bus>> ::tock_registers::Register
                for real_aliased<A> { type DataType = u16; }
            Read!(real_impl, real_aliased, u16,,);
            #fixed_pos_comment #[derive(Clone)]
            pub struct real_fixed_pos<A: ::tock_registers::Address<Bus: Bus>> {
                address: A,
                _phantom: ::tock_registers::internal::RealPhantom,
            }
            impl<A: ::tock_registers::Address<Bus: Bus>> real_fixed_pos<A> {
                #new_comment pub const unsafe fn new(address: A) -> Self {
                    Self { address, _phantom: ::tock_registers::internal::RealPhantom::new() }
                }
            }
            impl<A: ::tock_registers::Address<Bus: Bus>>
                ::tock_registers::internal::core::marker::Copy for real_fixed_pos<A> {}
            unsafe impl<A: ::tock_registers::Address<Bus: Bus>> ::tock_registers::Span
                for real_fixed_pos<A> {
                type Address = A;
                const SIZE: usize = <A::Bus as
                    ::tock_registers::Bus<<u32 as ::tock_registers::DataType>::Value>>::PADDED_SIZE;
                unsafe fn with_addr(address: A) -> Self {
                    Self { address, _phantom: ::tock_registers::internal::RealPhantom::new() }
                }
                type Borrowed<'a> = real_fixed_pos<::tock_registers::BorrowedAddress<'a, A>>;
            }
            impl<A: ::tock_registers::Address<Bus: Bus>> ::tock_registers::Register
                for real_fixed_pos<A> { type DataType = u32; }
            Read!(real_impl, real_fixed_pos, u32,,);
            #padded_pos_comment #[derive(Clone)]
            pub struct real_padded_pos<A: ::tock_registers::Address<Bus: Bus>> {
                address: A,
                _phantom: ::tock_registers::internal::RealPhantom,
            }
            impl<A: ::tock_registers::Address<Bus: Bus>> real_padded_pos<A> {
                #new_comment pub const unsafe fn new(address: A) -> Self {
                    Self { address, _phantom: ::tock_registers::internal::RealPhantom::new() }
                }
            }
            impl<A: ::tock_registers::Address<Bus: Bus>>
                ::tock_registers::internal::core::marker::Copy for real_padded_pos<A> {}
            unsafe impl<A: ::tock_registers::Address<Bus: Bus>> ::tock_registers::Span
                for real_padded_pos<A> {
                type Address = A;
                const SIZE: usize = <A::Bus as
                    ::tock_registers::Bus<<u8 as ::tock_registers::DataType>::Value>>::PADDED_SIZE;
                unsafe fn with_addr(address: A) -> Self {
                    Self { address, _phantom: ::tock_registers::internal::RealPhantom::new() }
                }
                type Borrowed<'a> = real_padded_pos<::tock_registers::BorrowedAddress<'a, A>>;
            }
            impl<A: ::tock_registers::Address<Bus: Bus>> ::tock_registers::Register
                for real_padded_pos<A> { type DataType = u8; }
            Read!(real_impl, real_padded_pos, u8,,);
        }
    };
    assert_tokens_eq(register_map(input, ProcMacro).unwrap(), expected);
}
