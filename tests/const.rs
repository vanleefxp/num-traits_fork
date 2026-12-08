#![feature(const_trait_impl, const_precise_live_drops)]

//! Const-context smoke tests for the num-traits fork.

use num_traits::{
    Bounded, CheckedAdd, CheckedDiv, CheckedEuclid, CheckedMul, CheckedNeg, CheckedRem, CheckedSub,
    ConstOne, ConstZero, Euclid, Inv, One, PrimInt, SaturatingAdd, Signed, WrappingAdd, Zero,
};

const fn checked_add<T: [const] CheckedAdd + Copy>(a: T, b: T) -> Option<T> {
    a.checked_add(&b)
}

const fn checked_sub<T: [const] CheckedSub + Copy>(a: T, b: T) -> Option<T> {
    a.checked_sub(&b)
}

const fn checked_mul<T: [const] CheckedMul + Copy>(a: T, b: T) -> Option<T> {
    a.checked_mul(&b)
}

const fn checked_div<T: [const] CheckedDiv + Copy>(a: T, b: T) -> Option<T> {
    a.checked_div(&b)
}

const fn checked_rem<T: [const] CheckedRem + Copy>(a: T, b: T) -> Option<T> {
    a.checked_rem(&b)
}

const fn checked_neg<T: [const] CheckedNeg + Copy>(a: T) -> Option<T> {
    a.checked_neg()
}

const fn checked_euclid<T: [const] CheckedEuclid + Copy>(a: T, b: T) -> Option<(T, T)> {
    a.checked_div_rem_euclid(&b)
}

const fn euclid<T: [const] Euclid + Copy>(a: T, b: T) -> (T, T) {
    a.div_rem_euclid(&b)
}

const fn signed_abs<T: [const] Signed + Copy>(a: T) -> T {
    a.abs()
}

const fn bounded_min<T: [const] Bounded>() -> T {
    T::min_value()
}

const fn saturated_add<T: [const] SaturatingAdd + Copy>(a: T, b: T) -> T {
    a.saturating_add(&b)
}

const fn wrapping_add<T: [const] WrappingAdd + Copy>(a: T, b: T) -> T {
    a.wrapping_add(&b)
}

#[test]
fn const_checked_arithmetic() {
    const SUM: Option<u32> = checked_add(2, 3);
    const OVERFLOW: Option<u32> = checked_add(u32::MAX, 1);
    const DIFFERENCE: Option<i32> = checked_sub(2, 3);
    const PRODUCT: Option<i8> = checked_mul(13, 10);
    const QUOTIENT: Option<i32> = checked_div(7, 0);
    const REMAINDER: Option<i32> = checked_rem(7, 3);
    const NEGATED: Option<i32> = checked_neg(7);

    assert_eq!(SUM, Some(5));
    assert_eq!(OVERFLOW, None);
    assert_eq!(DIFFERENCE, Some(-1));
    assert_eq!(PRODUCT, None);
    assert_eq!(QUOTIENT, None);
    assert_eq!(REMAINDER, Some(1));
    assert_eq!(NEGATED, Some(-7));
}

#[test]
fn const_euclid_signed_bounded_and_saturating() {
    const DIV_REM: (i32, i32) = euclid(-7, 4);
    const CHECKED_DIV_REM: Option<(i32, i32)> = checked_euclid(-7, 4);
    const ABS: i32 = signed_abs(-7i32);
    const MIN: i32 = bounded_min::<i32>();
    const SATURATED: u8 = saturated_add(255u8, 1);
    const WRAPPED: u8 = wrapping_add(255u8, 1);

    assert_eq!(DIV_REM, (-2, 1));
    assert_eq!(CHECKED_DIV_REM, Some((-2, 1)));
    assert_eq!(ABS, 7);
    assert_eq!(MIN, i32::MIN);
    assert_eq!(SATURATED, 255);
    assert_eq!(WRAPPED, 0);
}

#[test]
fn const_identities_and_associated_consts() {
    const CZERO: i32 = i32::ZERO;
    const CONE: i32 = i32::ONE;

    assert_eq!(CZERO, 0);
    assert_eq!(CONE, 1);
    assert_eq!(<i32 as Zero>::zero(), 0);
    assert_eq!(<i32 as One>::one(), 1);
}

#[test]
fn non_const_ops_still_work() {
    assert_eq!((-7.0f64).inv(), -1.0 / 7.0);
    assert_eq!(2u32.count_ones(), 1);
    assert_eq!(<u32 as PrimInt>::pow(2, 8), 256);
}
