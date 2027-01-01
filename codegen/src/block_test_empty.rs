// Licensed under the Apache License, Version 2.0 or the MIT License.
// SPDX-License-Identifier: Apache-2.0 OR MIT
// Copyright Tock Contributors 2026.
// Copyright Better Bytes 2026.

use crate::block::{bus_doc_comment, interface_doc_comment, lengths_doc_comment, real_doc_comment};
use crate::{Env::External, new_doc_comment, register_map, test_util::assert_tokens_eq};
use quote::quote;

// This also doubles as the test for Env::External code generation.
#[test]
fn empty() {
    let input = quote! {
        ::tock_registers
        #[buses(Mmio32)]
        pub foo {}
    };
    let interface_comment = interface_doc_comment();
    let lengths_comment = lengths_doc_comment();
    let bus_comment = bus_doc_comment();
    let real_comment = real_doc_comment();
    let new_comment = new_doc_comment();
    let expected = quote! {
        pub mod foo {
            #![allow(non_camel_case_types,dead_code,non_upper_case_globals)] use super::*;
            #interface_comment pub trait Interface {}
            impl<T: ::tock_registers::internal::core::ops::Deref<Target: Interface>>
                Interface for T {}
            #lengths_comment pub mod lengths {}
            #bus_comment #[allow(clippy::trait_duplication_in_bounds)]
            pub trait Bus: sealed::Bus { const SIZE: usize; }
            impl Bus for Mmio32 { const SIZE: usize = 0; }
            impl sealed::Bus for Mmio32 {}
            const _: () = {};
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
            impl<A: ::tock_registers::Address<Bus: Bus>> Interface for Real<A> where {}
            unsafe impl<A: ::tock_registers::Address<Bus: Bus>> ::tock_registers::Span for Real<A> {
                type Address = A;
                const SIZE: usize = <A::Bus as Bus>::SIZE;
                unsafe fn with_addr(address: A) -> Self {
                    Self { address, _phantom: ::tock_registers::internal::RealPhantom::new() }
                }
                type Borrowed<'a> = Real<::tock_registers::BorrowedAddress<'a, A>>;
            }
        }
    };
    assert_tokens_eq(register_map(input, External).unwrap(), expected);
}
