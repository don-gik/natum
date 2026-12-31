use super::*;

// --- NonZero ---
pub trait NonZero: Bits {}

impl<V: Bits> NonZero for B<V, 1> {}
impl<V: NonZero> NonZero for B<V, 0> {}

// --- BitDivRem ---
// Processes both division + remainder
#[diagnostic::on_unimplemented(
    message = "compile-time division by zero",
    label = "a value is divided by zero"
)]
pub trait BitDivRem<Rhs: Bits>: Bits {
    type Quot: Bits;
    type Mod: Bits;
}

impl<D: NonZero> BitDivRem<D> for Z {
    type Quot = Z;
    type Mod = Z;
}

// B0<U> / D
impl<U: Bits, D: NonZero> BitDivRem<D> for B<U, 0>
where
    U: BitDivRem<D>,
    Double<Mod<U, D>>: DivStep<D, Quot<U, D>>,
{
    type Quot = <Double<Mod<U, D>> as DivStep<D, Quot<U, D>>>::Quot;
    type Mod = <Double<Mod<U, D>> as DivStep<D, Quot<U, D>>>::Mod;
}

// B1<U> / D
impl<U: Bits, D: NonZero> BitDivRem<D> for B<U, 1>
where
    U: BitDivRem<D>,
    B<Mod<U, D>, 1>: DivStep<D, Quot<U, D>>,
{
    type Quot = <B<Mod<U, D>, 1> as DivStep<D, Quot<U, D>>>::Quot;
    type Mod = <B<Mod<U, D>, 1> as DivStep<D, Quot<U, D>>>::Mod;
}

// --- Internal Helpers ---
#[doc(hidden)]
pub trait DivStep<D: Bits, Q: Bits>: Bits {
    type Quot: Bits;
    type Mod: Bits;
}

impl<RCand: Bits, D: Bits, Q: Bits> DivStep<D, Q> for RCand
where
    RCand: BitCmp<D>,
    RCand: DivStepByOrd<D, Q, Ord<RCand, D>>,
{
    type Quot = <RCand as DivStepByOrd<D, Q, Ord<RCand, D>>>::Quot;
    type Mod = <RCand as DivStepByOrd<D, Q, Ord<RCand, D>>>::Mod;
}

#[doc(hidden)]
pub trait DivStepByOrd<D: Bits, Q: Bits, Order>: Bits {
    type Quot: Bits;
    type Mod: Bits;
}

// R_cand < D
impl<RCand: Bits, D: Bits, Q: Bits> DivStepByOrd<D, Q, Less> for RCand {
    type Quot = Double<Q>;
    type Mod = RCand;
}

// R_cand == D
impl<RCand: Bits, D: Bits, Q: Bits> DivStepByOrd<D, Q, Equal> for RCand {
    type Quot = B<Q, 1>;
    type Mod = Z;
}

// R_cand > D
impl<RCand: Bits, D: Bits, Q: Bits> DivStepByOrd<D, Q, Greater> for RCand
where
    RCand: BitSub<D>,
{
    type Quot = B<Q, 1>;
    type Mod = Diff<RCand, D>;
}
