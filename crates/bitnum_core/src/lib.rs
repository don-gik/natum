mod bits;
mod markers;
mod ops;

pub use bits::*;
pub use consts::*;
pub use markers::*;
pub use ops::*;

use core::marker::PhantomData;

#[doc(hidden)]
pub mod __private {
    use crate::{B, Bits};

    pub struct Byte<const V: u8>;

    pub trait PushByte<Acc: Bits> {
        type Out: Bits;
    }

    include!(concat!(env!("OUT_DIR"), "/byte_push.rs"));
}

pub mod consts {
    use crate::{B, Z};

    include!(concat!(env!("OUT_DIR"), "/consts.rs"));
}

#[doc(hidden)]
#[macro_export]
macro_rules! __push_bytes {
    ($acc:ty; $n:expr;) => {
        $acc
    };
    ($acc:ty; $n:expr; $shift:literal $(, $rest:literal)*) => {
        $crate::__push_bytes!(
            <$crate::__private::Byte<{
                let v: usize = $n;
                ((v as u64) >> $shift) as u8
            }> as $crate::__private::PushByte<$acc>>::Out;
            $n;
            $($rest),*
        )
    };
}

#[macro_export]
macro_rules! c {
    ($n:expr) => {
        $crate::__push_bytes!($crate::Z; $n; 56, 48, 40, 32, 24, 16, 8, 0)
    };
}
