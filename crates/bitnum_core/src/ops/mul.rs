use super::*;

// --- BitMul ---
pub trait BitMul<Rhs: Bits>: Bits {
    type Out: Bits;
}

impl<A: Bits> BitMul<Z> for A {
    type Out = Z;
}
impl<V: Bits> BitMul<B<V, 0>> for Z {
    type Out = Z;
}
impl<V: Bits> BitMul<B<V, 1>> for Z {
    type Out = Z;
}

impl<U: Bits, V: Bits> BitMul<B<V, 0>> for B<U, 0>
where
    B<U, 0>: BitMul<V>,
{
    type Out = Double<Prod<B<U, 0>, V>>;
}
impl<U: Bits, V: Bits> BitMul<B<V, 0>> for B<U, 1>
where
    B<U, 1>: BitMul<V>,
{
    type Out = Double<Prod<B<U, 1>, V>>;
}
impl<U: Bits, V: Bits> BitMul<B<V, 1>> for B<U, 0>
where
    B<U, 0>: BitMul<V>,
    Double<Prod<B<U, 0>, V>>: BitAdd<B<U, 0>>,
{
    type Out = Sum<Double<Prod<B<U, 0>, V>>, B<U, 0>>;
}
impl<U: Bits, V: Bits> BitMul<B<V, 1>> for B<U, 1>
where
    B<U, 1>: BitMul<V>,
    Double<Prod<B<U, 1>, V>>: BitAdd<B<U, 1>>,
{
    type Out = Sum<Double<Prod<B<U, 1>, V>>, B<U, 1>>;
}
