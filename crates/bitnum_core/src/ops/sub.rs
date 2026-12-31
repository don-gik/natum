use super::*;

// ── BitSub ---
#[diagnostic::on_unimplemented(
    message = "compile-time subtraction underflowed",
    label = "left-hand side is smaller than right-hand side"
)]
pub trait BitSub<Rhs: Bits>: Bits {
    type Out: Bits;
}

impl<A: Bits> BitSub<Z> for A {
    type Out = A;
}

impl<U: Bits, V: Bits> BitSub<B<V, 0>> for B<U, 0>
where
    U: BitSub<V>,
{
    type Out = Double<Diff<U, V>>;
}
impl<U: Bits, V: Bits> BitSub<B<V, 0>> for B<U, 1>
where
    U: BitSub<V>,
{
    type Out = B<Diff<U, V>, 1>;
}
impl<U: Bits, V: Bits> BitSub<B<V, 1>> for B<U, 0>
where
    U: BitSub<Inc<V>>,
{
    type Out = B<Diff<U, Inc<V>>, 1>;
}
impl<U: Bits, V: Bits> BitSub<B<V, 1>> for B<U, 1>
where
    U: BitSub<V>,
{
    type Out = Double<Diff<U, V>>;
}
