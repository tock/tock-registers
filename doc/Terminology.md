# Terminology

## Bus and Address

The `Bus` and `Address` traits are defined in [`bus.rs`](../src/bus.rs).

A bus is a transport used to talk to registers, such as a memory bus or I/O port
system. A bus type implements the `Bus<T>` trait. `Mmio32` and `Mmio64` are bus
types.

An address is a type or instance of a type that refers to a location on a
register bus. Addresses implement the Address trait, defined in
[`bus.rs`](../src/bus.rs). `Mmio32Ptr`, `Mmio64Ptr`, `Mmio32PtrNullable`, and
`Mmio64PtrNullable` (all defined in [`mmio.rs`](../src/mmio.rs)) are address
types. `BorrowedAddress<A>` is an address type, that wraps an inner address
type.

There is a one-to-many relationship between buses and addresses: each bus may
have multiple address types, but each address type can only refer to a single
bus.

`Address` doesn't correspond exactly to the concept of an "address" in Rust,
i.e. it is not necessarily a `usize`. Some hardware may use smaller values to
address registers (such as `u8`). The `Mmio*` address types wrap pointer types,
and can carry provenance.

## Register span

A contiguous span of addresses within a single bus' address space. This term is
generally used in connection to the `tock_registers::Span` trait (defined in
[bus.rs](../src/bus.rs)), which is used to nest things inside arrays and
register blocks.

## Layout and field types

A **Layout** is a top-level definition in a `tock_registers::register_map!`
invocation. Each layout is further categorized as a:

- **single register:** A layout with a single element type. Defined using
  `$name: $type ({ $operations... })?` syntax.
- **register block:** A layout consisting of a list of named fields. Defined
  using `$name { $fields... }` syntax.

Examples:

```rust
register_map_mmio32! {
    // A single register layout
    a: u8 { Read },

    // A register block layout
    b {
        // `c` is *not* a layout, it is a field of the register block
        0 => c: u8 { Read, Write },
    },

    // This is also a single register layout, even though it contains a register
    // block. This is because register_map! is not aware that the element type
    // is a register block, it merely sees that it uses the single register
    // syntax.
    d: b,
}
```

Each field in a register block can be either a register or padding:

```rust
register_map_mmio32! {
    uart {
        0 => status: u8 { Read },       // `status` is a field.
        1 => _,                         // padding is a field.
        2 => ctrl: u8 { Read, Write },  // `ctrl` is a field.
    },
}
```

A single register is categorized as a:

- **definition:** A register with a primitive element type and operation list.
- **reference:** A register that refers to a different layout and lacks an
  operation list.

Examples:

```rust
register_map_mmio32! {
    a: u8 { Read },  // definition
    b: a,            // reference (refers to `a`)
    c {
        0 => d: u8 { Read },  // definition
        1 => e: a,            // reference (refers to `a`)
    },
}
```

A single register is categorized as a *scalar* register or an *array* register
based on whether its type specification contains an array:

```rust
register_map_mmio32! {
    a: u8 { Read },                // A scalar register
    b: [u8; 2] { Read },           // An array register
    c {
        0 => d: u8 { Read },       // A scalar register field
        1 => e: [u8; 2] { Read },  // An array register field
    },

    // Like with "single" versus "block", the difference between "scalar" and
    // "array" is based only on the syntax of the register/field, not based on
    // what it points to. Therefore:

    f: b,                // A scalar register
    g: [a; 2],           // An array register
    h {
        0 => i: b,       // A scalar register field
        1 => j: [a; 2],  // An array register field
    },
    k: c,                // A scalar register
}
```

To sum it all up:

```rust
register_map_mmio32! {
    a: u8 { Read },       // A single scalar register definition layout
    b: a,                 // A single scalar register reference layout
    c: [u8; 2] { Read },  // A single array register definition layout
    d: [a; 2],            // A single array register reference layout

    // A register block layout
    e {
        0 => f: u8 { Read },       // A scalar register definition field
        1 => g: a,                 // A scalar register reference field
        2 => h: [u8; 2] { Read },  // An array register definition field
        4 => i: [a; 2],            // An array register reference field
        6 => _: 1,                 // A padding field
    }
}
```
