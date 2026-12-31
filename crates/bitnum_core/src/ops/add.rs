use super::*;

// ── BitAdd ---
pub trait BitAdd<Rhs: Bits>: Bits {
    type Out: Bits;
}

impl<A: Bits> BitAdd<Z> for A {
    type Out = A;
}
impl<V: Bits> BitAdd<B<V, 0>> for Z {
    type Out = B<V, 0>;
}
impl<V: Bits> BitAdd<B<V, 1>> for Z {
    type Out = B<V, 1>;
}

impl<U: Bits, V: Bits> BitAdd<B<V, 0>> for B<U, 0>
where
    U: BitAdd<V>,
{
    type Out = Double<Sum<U, V>>;
}
impl<U: Bits, V: Bits> BitAdd<B<V, 1>> for B<U, 0>
where
    U: BitAdd<V>,
{
    type Out = B<Sum<U, V>, 1>;
}
impl<U: Bits, V: Bits> BitAdd<B<V, 0>> for B<U, 1>
where
    U: BitAdd<V>,
{
    type Out = B<Sum<U, V>, 1>;
}
impl<U: Bits, V: Bits> BitAdd<B<V, 1>> for B<U, 1>
where
    U: BitAdd<V>,
{
    type Out = Double<Inc<Sum<U, V>>>;
}
