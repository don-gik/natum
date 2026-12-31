use super::*;

// --- Bits trait ---
pub trait Bits: Copy + 'static {
    const USIZE: usize;
    type Inc: Bits;
    type Double: Bits;
    type Half: Bits;
}

pub type Double<T> = <T as Bits>::Double;
pub type Inc<T> = <T as Bits>::Inc;
pub type Half<T> = <T as Bits>::Half;

// ── Z ---
#[derive(Copy, Clone)]
pub struct Z;

impl Bits for Z {
    const USIZE: usize = 0;
    type Inc = B<Z, 1>;
    type Double = Z;
    type Half = Z;
}

// --- B ---
pub struct B<R, const BIT: u8>(PhantomData<R>);

// ── B<R, 0> ---
impl<R> Copy for B<R, 0> {}
impl<R> Clone for B<R, 0> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<R: Bits> Bits for B<R, 0> {
    const USIZE: usize = R::USIZE * 2;
    type Inc = B<R, 1>;
    type Double = B<Self, 0>;
    type Half = R;
}

// --- B<R, 1> ---
impl<R> Copy for B<R, 1> {}
impl<R> Clone for B<R, 1> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<R: Bits> Bits for B<R, 1> {
    const USIZE: usize = R::USIZE * 2 + 1;
    type Inc = B<Inc<R>, 0>;
    type Double = B<Self, 0>;
    type Half = R;
}
