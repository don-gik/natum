use super::*;

// --- BitShl ---
pub trait BitShl<Rhs: Bits>: Bits {
    type Out: Bits;
}

impl<A: Bits> BitShl<Z> for A {
    type Out = A;
}

impl<A: Bits, V: Bits> BitShl<B<V, 0>> for A
where
    A: BitShl<V>,
    Shleft<A, V>: BitShl<V>,
{
    type Out = Shleft<Shleft<A, V>, V>;
}
impl<A: Bits, V: Bits> BitShl<B<V, 1>> for A
where
    A: BitShl<V>,
    Shleft<A, V>: BitShl<V>,
{
    type Out = Double<Shleft<Shleft<A, V>, V>>;
}

// --- BitShr ---
pub trait BitShr<Rhs: Bits>: Bits {
    type Out: Bits;
}

impl<A: Bits> BitShr<Z> for A {
    type Out = A;
}

impl<A: Bits, V: Bits> BitShr<B<V, 0>> for A
where
    A: BitShr<V>,
    Shright<A, V>: BitShr<V>,
{
    type Out = Shright<Shright<A, V>, V>;
}
impl<A: Bits, V: Bits> BitShr<B<V, 1>> for A
where
    A: BitShr<V>,
    Shright<A, V>: BitShr<V>,
{
    type Out = Half<Shright<Shright<A, V>, V>>;
}
