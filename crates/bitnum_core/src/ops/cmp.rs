use super::*;

// --- Marker trait for markers ---
mod sealed {
    pub trait Sealed {}
    impl Sealed for super::Less {}
    impl Sealed for super::Equal {}
    impl Sealed for super::Greater {}
}

pub trait Ordering: sealed::Sealed {
    type TieBreak<IfEqual: Ordering>: Ordering;
}

// --- Markers for cmp ---
pub struct Less;
pub struct Equal;
pub struct Greater;

impl Ordering for Less {
    type TieBreak<IfEqual: Ordering> = Less;
}
impl Ordering for Equal {
    type TieBreak<IfEqual: Ordering> = IfEqual;
}
impl Ordering for Greater {
    type TieBreak<IfEqual: Ordering> = Greater;
}

// --- BitCmp ---
pub trait BitCmp<Rhs: Bits>: Bits {
    type Out: Ordering;
}

impl BitCmp<Z> for Z {
    type Out = Equal;
}
impl<V: Bits> BitCmp<B<V, 0>> for Z {
    type Out = Less;
}
impl<V: Bits> BitCmp<B<V, 1>> for Z {
    type Out = Less;
}
impl<U: Bits> BitCmp<Z> for B<U, 0> {
    type Out = Greater;
}
impl<U: Bits> BitCmp<Z> for B<U, 1> {
    type Out = Greater;
}

// Same lower bits
impl<U: Bits, V: Bits> BitCmp<B<V, 0>> for B<U, 0>
where
    U: BitCmp<V>,
{
    type Out = Ord<U, V>;
}
impl<U: Bits, V: Bits> BitCmp<B<V, 1>> for B<U, 1>
where
    U: BitCmp<V>,
{
    type Out = Ord<U, V>;
}
// Different lower bits
impl<U: Bits, V: Bits> BitCmp<B<V, 1>> for B<U, 0>
where
    U: BitCmp<V>,
{
    type Out = <Ord<U, V> as Ordering>::TieBreak<Less>;
}
impl<U: Bits, V: Bits> BitCmp<B<V, 0>> for B<U, 1>
where
    U: BitCmp<V>,
{
    type Out = <Ord<U, V> as Ordering>::TieBreak<Greater>;
}
