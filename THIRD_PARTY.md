# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `num-traits`

Copyright (c) 2014 The Rust Project Developers, under the [MIT](licenses/num-traits/LICENSE-MIT) or
[Apache-2.0](licenses/num-traits/LICENSE-APACHE) license, as you choose.

| Files | Follow |
|:--|:--|
| `num_traits/src` | The interface of version 0.2.19: the names of the traits, their methods and signatures, and what each method does. The default bodies of `ToPrimitive` and `FromPrimitive`, `clamp`, `clamp_min` and `clamp_max`, the body of `checked_pow` and the impls for `Wrapping<T>` follow the crate's |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository. The
contracts, the definitions and the proofs are new.

## Rattle's library

Most methods here call the method of the same name that Rattle's library has for each integer type, and their contracts
are proved from the library's. The definitions in `num_traits/specs/Lib.antt` name some of the library's own:
`count_ones`, `rotate_left`, `LeadingZeros`, `SwapsBytes`, `ReversesBits`, `big_endian`, `little_endian`, `power`,
`wrapped`, `IsRadix` and the grammar of a number's text. [Rattle](https://github.com/anthropics/rattle) and its
library are under the Apache License 2.0. They aren't part of this repository, but a program that you build contains
parts of them.

## The random numbers of the tests

`tests/oracle/src/main.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.
