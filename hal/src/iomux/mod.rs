use paste::paste;
use seq_macro::seq;

pub mod iomux_traits;
pub use iomux_traits::*;

#[macro_export]
macro_rules! pin_periph_new {(
        $peri:ident,
        $s_peri: ident,
        $dma_chan: literal,
        $($pin:ident),+ $(,)?
        $(; $($extra_name:ident : $extra_ty:ty),* $(,)?)?
    ) => {
        paste! {
            pub fn new<
                $(
                    [<$pin:camel>],
                    const [<$pin:upper _N>]: usize,
                    const [<$pin:upper _F>]: u8,
                )+
            >(
                $s_peri: pac::[<$peri>],
                iomux: &Iomux,
                _chan: dma::Channel<$dma_chan>
                $($(, $extra_name: $extra_ty)*)?
                $(
                    ,$pin: [<$pin:camel>]
                )+
            ) -> Self
            where
                $(
                    [<$pin:camel>]: Supports<[<$peri $pin:camel>], [<$pin:upper _F>]> + Pin<[<$pin:upper _N>]>,
                )+
            {
                iomux
                    $(
                        .set(&$pin)
                    )+;
                $(
                    let _ = $pin;
                )+
                Self::init(&$s_peri $($(, $extra_name)*)?);
                Self { $s_peri, _chan }
            }
        }
    };
}

use crate::pac;

#[derive(PartialEq)]
pub enum PinMode {
    I,
    O,
    IO,
    A,
}
pub trait PinFunction {
    const INE: PinMode;
}
pub trait Supports<F: PinFunction, const PF: u8> {}
pub trait Pin<const PINCM: usize> {}

pub struct Iomux {
    iomux: pac::Iomux,
}

// TODO: Input support
impl Iomux {
    pub fn new(iomux: pac::Iomux) -> Self {
        Self { iomux }
    }

    pub fn in_ena(&self, pincm: usize) {
        self.iomux
            .iomux_pincm(pincm)
            .modify(|_, w| w.inena().enable());
    }

    pub fn in_dsa(&self, pincm: usize) {
        self.iomux
            .iomux_pincm(pincm)
            .modify(|_, w| w.inena().disable());
    }

    pub fn set<P, F, const PINCM: usize, const PF: u8>(&self, _pin: &P) -> &Self
    where
        F: PinFunction,
        P: Pin<PINCM> + Supports<F, PF>,
    {
        self.iomux.iomux_pincm(PINCM).write(|w| {
            unsafe { w.pf().bits(PF) };
            w.pc().connected()
        });

        if F::INE == PinMode::I {
            self.in_ena(PINCM);
        }
        self
    }
}

macro_rules! gpio_bundle {
    ($port:ident, $bundle:ident, $start:literal, $end:literal) => {
        seq!(N in $start..$end {
            paste! {
                pub struct $bundle {
                    #(pub [<p $port:lower N>]: [<P $port N>],)*
                }

                impl $bundle {
                    pub fn new() -> Self {
                        Self {
                            #([<p $port:lower N>]: [<P $port N>] {},)*
                        }
                    }
                }
            }
        });
    };
}

gpio_bundle!(A, GpioaPinBundle, 0, 31);
gpio_bundle!(B, GpiobPinBundle, 0, 32);
gpio_bundle!(C, GpiocPinBundle, 0, 10);
