use bitnum::*;
use core::alloc::Layout as AllocLayout;
use core::marker::PhantomData;

#[derive(Copy, Clone)]
struct Layout<Size, Align>(PhantomData<(Size, Align)>);

impl<Size: Bits, Align: Bits> Layout<Size, Align> {
    pub const SIZE: usize = Size::USIZE;
    pub const ALIGN: usize = Align::USIZE;

    pub const ALLOC: AllocLayout = match AllocLayout::from_size_align(Self::SIZE, Self::ALIGN) {
        Ok(l) => l,
        Err(_) => panic!("invalid layout: align must be a power of two and size must not overflow"),
    };

    pub const fn new() -> Self {
        const {
            let _ = Self::ALLOC;
        }
        Self(PhantomData)
    }

    pub const fn to_alloc_layout(self) -> core::alloc::Layout {
        Self::ALLOC
    }
}

fn main() {
    let a = Layout::<_16, _8>::new();
    let _raw = a.to_alloc_layout();

    let _bad = Layout::<_16, _6>::new();
}
