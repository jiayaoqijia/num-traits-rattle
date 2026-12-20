#!/usr/bin/env python3
# Copyright 2026 The num-traits-rattle Authors
# SPDX-License-Identifier: GPL-3.0-only
"""Writes num_traits/proofs/Bits.antt: the answers to the goals of `PrimInt` that the default tactic leaves.

Rattle's library states a method of an unsigned type on the number itself, and `PrimInt` states it on the number
modulo 2 ^ bits, which is the same number since it is below 2 ^ bits. For `usize`, the library's width is a variable
that is known to be 64. Each answer says just that. Run it from the repository's root.
"""

import re

from wrap import wrapped

WIDTH = (
    "    let width : usize_bits ≡ 64 =\n"
    "      same_exponent usize_bits 64 (sym known.target-width ∙ known.wide_words.address_space) in\n"
)

# The method, its step in the body, the argument that holds the number, whether the result is a number of the type,
# and the library's fact at a width `w` about the number `s` and the result `r`.
WORD = [
    ("count_ones", "count_ones", "self!", False, "r ≡ count_ones w s", ".0"),
    ("count_zeros", "count_zeros", "self!", False, "r + count_ones w s ≡ w", ""),
    ("leading_ones", "leading_ones", "self!", False, "LeadingZeros w (complement w s) r", ""),
    ("leading_zeros", "leading_zeros", "self!", False, "LeadingZeros w s r", ""),
    ("trailing_ones", "trailing_ones", "self!", False, "TrailingZeros w (complement w s) r", ""),
    ("trailing_zeros", "trailing_zeros", "self!", False, "TrailingZeros w s r", ""),
    ("rotate_left", "rotate_left", "self!", True, "r ≡ rotate_left w s known.args.n!", ""),
    ("rotate_right", "rotate_right", "self!", True, "r ≡ rotate_right w s known.args.n!", ""),
    ("swap_bytes", "swap_bytes", "self!", True, "SwapsBytes (w / 8) s r", ""),
    ("reverse_bits", "reverse_bits", "self!", True, "ReversesBits w s r", ""),
    ("from_be", "from_be", "x!", True, "SwapsBytes (w / 8) s r", ""),
    ("to_be", "to_be", "self!", True, "SwapsBytes (w / 8) s r", ""),
]

names = []
answers = []


def answer(type_name, method, body, trait="int-impl-PrimInt"):
    name = f"{trait}-for-{type_name}-{method}-returns"
    names.append(name + "-goal")
    answers.append(f"pub {name} {{𝓁}} : {name}-goal {{𝓁}}\n{name} known =\n{body}\n")


for bits in (16, 32, 64, 128):
    for method, fact in (("count_ones", "known.count_ones.ensures.value.0"),
        ("count_zeros", "known.count_zeros.ensures.value")):
        answer(
            f"u{bits}",
            method,
            f"    let same : known.args.self! % 2 ^ {bits} ≡ known.args.self! = omega known.ranges.self! in\n"
            f"    rw same {fact}",
        )

for bits in (8, 16, 32, 64, 128):
    answer(
        f"u{bits}",
        "pow",
        "    rw (power_of_natural known.args.self! known.args.exp!) (ap pos known.wrapping_pow.ensures.value)",
    )

for method, step, argument, is_number, fact, field in WORD:
    s = f"known.args.{argument}"
    r = f"known.{step}.result"
    body = WIDTH
    body += f"    let same : {s} % 2 ^ 64 ≡ {s} = omega (known.ranges.{argument}, known.wide_words.address_space) in\n"
    rewrites = "same"
    if is_number:
        body += f"    let back : {r} % 2 ^ 64 ≡ {r} = omega (known.{step}.range, known.wide_words.address_space) in\n"
        rewrites = "(same, back)"
    motive = re.sub(r"\bs\b", s, fact)
    motive = re.sub(r"\br\b", r, motive)
    body += f"    rw {rewrites}\n      (subst (λ w. {motive})\n        width known.{step}.ensures.value{field})"
    answer("usize", method, body)

answer(
    "usize",
    "pow",
    WIDTH
    + "    rw (power_of_natural known.args.self! known.args.exp!)\n"
    + "      (ap pos (subst (λ w. known.wrapping_pow.result ≡ known.args.self! ^ known.args.exp! % 2 ^ w)\n"
    + "        width known.wrapping_pow.ensures.value))",
)

# ---- `Pow`

for exponent in ("u8", "u16", "u32"):
    for bits in (8, 16, 32, 64, 128):
        answer(
            f"u{bits}",
            "pow",
            "    rw (power_of_natural known.args.self! known.args.rhs!) (ap pos known.wrapping_pow.ensures.value)",
            f"pow-impl-Pow-{exponent}",
        )
    answer(
        "usize",
        "pow",
        WIDTH
        + "    rw (power_of_natural known.args.self! known.args.rhs!)\n"
        + "      (ap pos (subst (λ w. known.wrapping_pow.result ≡ known.args.self! ^ known.args.rhs! % 2 ^ w)\n"
        + "        width known.wrapping_pow.ensures.value))",
        f"pow-impl-Pow-{exponent}",
    )

SPLIT = (
    "    let whole : known.args.rhs! ≡ known.high!.result * 4294967296 + known.low!.result =\n"
    "      omega (known.low!.is, known.high!.is) in\n"
    "    rw (power_of_natural known.args.self! known.args.rhs!)\n"
    "      (ap pos (rw whole (split_power {width} {bits} _ _ _ _ _ _ _ _ {same}\n"
    "        known.wrapping_pow.ensures.value known.wrapping_pow-lifted!.ensures.value\n"
    "        known.wrapping_pow-2.ensures.value known.wrapping_pow-3.ensures.value\n"
    "        known.wrapping_mul.ensures.value)))"
)
for bits in (8, 16, 32, 64, 128):
    answer(f"u{bits}", "pow", SPLIT.format(width=bits, bits=bits, same="refl"), "pow-impl-Pow-usize")
answer("usize", "pow", WIDTH + SPLIT.format(width="usize_bits", bits=64, same="width"), "pow-impl-Pow-usize")

SIGNED = (
    "    signed_power {bits} omega known.args.self! known.args.rhs! known.as_-bits!.result known.pow.result\n"
    "      known.as_.result (omega ({small}))\n"
    "      known.as_-bits!.ensures.value known.pow.ensures.value known.as_.ensures.value"
)
for bits in (8, 16, 32, 64, 128):
    answer(f"i{bits}", "pow", SIGNED.format(bits=bits, small="known.pow.range"), "pow-impl-Pow-usize")
answer("isize", "pow", SIGNED.format(bits=64, small="known.pow.range, known.wide_words.address_space"),
    "pow-impl-Pow-usize")

header = """-- Copyright 2026 The num-traits-rattle Authors
-- SPDX-License-Identifier: GPL-3.0-only

-- Generated by tools/bit_proofs.py. Don't edit it by hand.
--
-- The answers to the goals of `PrimInt` for the unsigned types. Rattle's library states a method on the number
-- itself, and `PrimInt` on the number modulo 2 ^ bits, which is the same number. For `usize` the library's width is
-- a variable that is known to be 64.
from RattleGenerated.Prelude use ThisTarget
mod Bits ⦃this_target : ThisTarget⦄ where

from Prim.Native.Nat use ℕ, ◌%◌, ◌*◌, ◌+◌, ◌/◌, ◌<◌, ◌^◌
from Rattle.core.specs.Numbers.BitOrder use ReversesBits, SwapsBytes, complement
from Rattle.core.specs.Numbers.Bits use LeadingZeros, TrailingZeros, count_ones, rotate_left, rotate_right
from Rattle.num_traits.crate.needs use
"""
header += ",\n".join("    " + name for name in names) + "\n"
header += """from Rattle.num_traits.crate.proofs.Powers use power_of_natural, signed_power, split_power
from RattleGenerated.Prelude use usize_bits
from RattleIntegers.Integer use pos
from native.Bits use two-pow-lt-two-pow
from std.Logic use inl, inr, ◌⊎◌
from std.Path use ap, refl, subst, sym, ◌∙◌, ◌≡◌

-- A word's width is known by its power of two.
same_exponent : (a b : ℕ) → 2 ^ a ≡ 2 ^ b → a ≡ b
same_exponent a b same =
    let cases : (a < b) ⊎ ((a ≡ b) ⊎ (b < a)) = omega in
    elim cases [
      | inl less ↦ absurd (omega (two-pow-lt-two-pow a b less))
      | inr rest ↦ elim rest [ inl equal ↦ equal | inr more ↦ absurd (omega (two-pow-lt-two-pow b a more)) ]
    ]

"""
with open("num_traits/proofs/Bits.antt", "w") as out:
    out.write(wrapped(header + "\n".join(answers)))
