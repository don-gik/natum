use super::*;

#[diagnostic::on_unimplemented(
    message = "expected a power of two (1, 2, 4, 8, ...)",
    label = "not a power of two"
)]
pub trait PowerOfTwo: Bits {}

impl PowerOfTwo for B<Z, 1> {}
impl<U: PowerOfTwo> PowerOfTwo for B<U, 0> {}
