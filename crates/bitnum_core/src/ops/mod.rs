mod add;
mod cmp;
mod div;
mod mul;
mod shift;
mod sub;

pub use add::*;
pub use cmp::*;
pub use div::*;
pub use mul::*;
pub use shift::*;
pub use sub::*;

pub type Sum<X, Y> = <X as BitAdd<Y>>::Out;
pub type Diff<X, Y> = <X as BitSub<Y>>::Out;
pub type Prod<X, Y> = <X as BitMul<Y>>::Out;
pub type Ord<X, Y> = <X as BitCmp<Y>>::Out;
pub type Shleft<X, Y> = <X as BitShl<Y>>::Out;
pub type Shright<X, Y> = <X as BitShr<Y>>::Out;
pub type Quot<X, Y> = <X as BitDivRem<Y>>::Quot;
pub type Mod<X, Y> = <X as BitDivRem<Y>>::Mod;

use super::*;
