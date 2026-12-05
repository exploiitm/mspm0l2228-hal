use paste::paste;
use seq_macro::seq;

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
                        .set($pin)
                    )+;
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

    pub fn set<P, F, const PINCM: usize, const PF: u8>(&self, _pin: P) -> &Self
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

pub struct ClkOut;
impl PinFunction for ClkOut {
    const INE: PinMode = PinMode::O;
}
pub struct Comp0Out;
impl PinFunction for Comp0Out {
    const INE: PinMode = PinMode::O;
}
pub struct FccIn;
impl PinFunction for FccIn {
    const INE: PinMode = PinMode::I;
}
pub struct Gpioa0;
impl PinFunction for Gpioa0 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpioa1;
impl PinFunction for Gpioa1 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpioa10;
impl PinFunction for Gpioa10 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpioa11;
impl PinFunction for Gpioa11 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpioa12;
impl PinFunction for Gpioa12 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpioa13;
impl PinFunction for Gpioa13 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpioa14;
impl PinFunction for Gpioa14 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpioa15;
impl PinFunction for Gpioa15 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpioa16;
impl PinFunction for Gpioa16 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpioa17;
impl PinFunction for Gpioa17 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpioa18;
impl PinFunction for Gpioa18 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpioa19;
impl PinFunction for Gpioa19 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpioa2;
impl PinFunction for Gpioa2 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpioa20;
impl PinFunction for Gpioa20 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpioa21;
impl PinFunction for Gpioa21 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpioa22;
impl PinFunction for Gpioa22 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpioa23;
impl PinFunction for Gpioa23 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpioa24;
impl PinFunction for Gpioa24 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpioa25;
impl PinFunction for Gpioa25 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpioa26;
impl PinFunction for Gpioa26 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpioa27;
impl PinFunction for Gpioa27 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpioa28;
impl PinFunction for Gpioa28 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpioa29;
impl PinFunction for Gpioa29 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpioa3;
impl PinFunction for Gpioa3 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpioa30;
impl PinFunction for Gpioa30 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpioa4;
impl PinFunction for Gpioa4 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpioa5;
impl PinFunction for Gpioa5 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpioa6;
impl PinFunction for Gpioa6 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpioa7;
impl PinFunction for Gpioa7 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpioa8;
impl PinFunction for Gpioa8 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpioa9;
impl PinFunction for Gpioa9 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpiob0;
impl PinFunction for Gpiob0 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpiob1;
impl PinFunction for Gpiob1 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpiob10;
impl PinFunction for Gpiob10 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpiob11;
impl PinFunction for Gpiob11 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpiob12;
impl PinFunction for Gpiob12 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpiob13;
impl PinFunction for Gpiob13 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpiob14;
impl PinFunction for Gpiob14 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpiob15;
impl PinFunction for Gpiob15 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpiob16;
impl PinFunction for Gpiob16 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpiob17;
impl PinFunction for Gpiob17 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpiob18;
impl PinFunction for Gpiob18 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpiob19;
impl PinFunction for Gpiob19 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpiob2;
impl PinFunction for Gpiob2 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpiob20;
impl PinFunction for Gpiob20 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpiob21;
impl PinFunction for Gpiob21 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpiob22;
impl PinFunction for Gpiob22 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpiob23;
impl PinFunction for Gpiob23 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpiob24;
impl PinFunction for Gpiob24 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpiob25;
impl PinFunction for Gpiob25 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpiob26;
impl PinFunction for Gpiob26 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpiob27;
impl PinFunction for Gpiob27 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpiob28;
impl PinFunction for Gpiob28 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpiob29;
impl PinFunction for Gpiob29 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpiob3;
impl PinFunction for Gpiob3 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpiob30;
impl PinFunction for Gpiob30 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpiob31;
impl PinFunction for Gpiob31 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpiob4;
impl PinFunction for Gpiob4 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpiob5;
impl PinFunction for Gpiob5 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpiob6;
impl PinFunction for Gpiob6 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpiob7;
impl PinFunction for Gpiob7 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpiob8;
impl PinFunction for Gpiob8 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpiob9;
impl PinFunction for Gpiob9 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpioc0;
impl PinFunction for Gpioc0 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpioc1;
impl PinFunction for Gpioc1 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpioc2;
impl PinFunction for Gpioc2 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpioc3;
impl PinFunction for Gpioc3 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpioc4;
impl PinFunction for Gpioc4 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpioc5;
impl PinFunction for Gpioc5 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpioc6;
impl PinFunction for Gpioc6 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpioc7;
impl PinFunction for Gpioc7 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpioc8;
impl PinFunction for Gpioc8 {
    const INE: PinMode = PinMode::IO;
}
pub struct Gpioc9;
impl PinFunction for Gpioc9 {
    const INE: PinMode = PinMode::IO;
}
pub struct HfclkIn;
impl PinFunction for HfclkIn {
    const INE: PinMode = PinMode::I;
}
pub struct I2C0Scl;
impl PinFunction for I2C0Scl {
    const INE: PinMode = PinMode::IO;
}
pub struct I2C0Sda;
impl PinFunction for I2C0Sda {
    const INE: PinMode = PinMode::IO;
}
pub struct I2C1Scl;
impl PinFunction for I2C1Scl {
    const INE: PinMode = PinMode::IO;
}
pub struct I2C1Sda;
impl PinFunction for I2C1Sda {
    const INE: PinMode = PinMode::IO;
}
pub struct I2C2Scl;
impl PinFunction for I2C2Scl {
    const INE: PinMode = PinMode::IO;
}
pub struct I2C2Sda;
impl PinFunction for I2C2Sda {
    const INE: PinMode = PinMode::IO;
}
pub struct Lcden;
impl PinFunction for Lcden {
    const INE: PinMode = PinMode::A;
}
pub struct Lcdlfclk;
impl PinFunction for Lcdlfclk {
    const INE: PinMode = PinMode::IO;
}
pub struct Lcdson;
impl PinFunction for Lcdson {
    const INE: PinMode = PinMode::IO;
}
pub struct LfclkIn;
impl PinFunction for LfclkIn {
    const INE: PinMode = PinMode::I;
}
pub struct RtcOut;
impl PinFunction for RtcOut {
    const INE: PinMode = PinMode::O;
}
pub struct Spi0Cs0;
impl PinFunction for Spi0Cs0 {
    const INE: PinMode = PinMode::IO;
}
pub struct Spi0Cs1;
impl PinFunction for Spi0Cs1 {
    const INE: PinMode = PinMode::IO;
}
pub struct Spi0Cs2;
impl PinFunction for Spi0Cs2 {
    const INE: PinMode = PinMode::IO;
}
pub struct Spi0Cs3;
impl PinFunction for Spi0Cs3 {
    const INE: PinMode = PinMode::IO;
}
pub struct Spi0Pico;
impl PinFunction for Spi0Pico {
    const INE: PinMode = PinMode::IO;
}
pub struct Spi0Poci;
impl PinFunction for Spi0Poci {
    const INE: PinMode = PinMode::IO;
}
pub struct Spi0Sck;
impl PinFunction for Spi0Sck {
    const INE: PinMode = PinMode::IO;
}
pub struct Spi1Cs0;
impl PinFunction for Spi1Cs0 {
    const INE: PinMode = PinMode::IO;
}
pub struct Spi1Cs1;
impl PinFunction for Spi1Cs1 {
    const INE: PinMode = PinMode::IO;
}
pub struct Spi1Cs2;
impl PinFunction for Spi1Cs2 {
    const INE: PinMode = PinMode::IO;
}
pub struct Spi1Cs3;
impl PinFunction for Spi1Cs3 {
    const INE: PinMode = PinMode::IO;
}
pub struct Spi1Pico;
impl PinFunction for Spi1Pico {
    const INE: PinMode = PinMode::IO;
}
pub struct Spi1Poci;
impl PinFunction for Spi1Poci {
    const INE: PinMode = PinMode::IO;
}
pub struct Spi1Sck;
impl PinFunction for Spi1Sck {
    const INE: PinMode = PinMode::IO;
}
pub struct Swclk;
impl PinFunction for Swclk {
    const INE: PinMode = PinMode::I;
}
pub struct Swdio;
impl PinFunction for Swdio {
    const INE: PinMode = PinMode::IO;
}
pub struct Tima0C0;
impl PinFunction for Tima0C0 {
    const INE: PinMode = PinMode::IO;
}
pub struct Tima0C0N;
impl PinFunction for Tima0C0N {
    const INE: PinMode = PinMode::O;
}
pub struct Tima0C1;
impl PinFunction for Tima0C1 {
    const INE: PinMode = PinMode::IO;
}
pub struct Tima0C1N;
impl PinFunction for Tima0C1N {
    const INE: PinMode = PinMode::O;
}
pub struct Tima0C2;
impl PinFunction for Tima0C2 {
    const INE: PinMode = PinMode::IO;
}
pub struct Tima0C2N;
impl PinFunction for Tima0C2N {
    const INE: PinMode = PinMode::O;
}
pub struct Tima0C3;
impl PinFunction for Tima0C3 {
    const INE: PinMode = PinMode::IO;
}
pub struct Tima0C3N;
impl PinFunction for Tima0C3N {
    const INE: PinMode = PinMode::O;
}
pub struct TimaFal0;
impl PinFunction for TimaFal0 {
    const INE: PinMode = PinMode::I;
}
pub struct TimaFal1;
impl PinFunction for TimaFal1 {
    const INE: PinMode = PinMode::I;
}
pub struct TimaFal2;
impl PinFunction for TimaFal2 {
    const INE: PinMode = PinMode::I;
}
pub struct Timg0C0;
impl PinFunction for Timg0C0 {
    const INE: PinMode = PinMode::IO;
}
pub struct Timg0C1;
impl PinFunction for Timg0C1 {
    const INE: PinMode = PinMode::IO;
}
pub struct Timg12C0;
impl PinFunction for Timg12C0 {
    const INE: PinMode = PinMode::IO;
}
pub struct Timg12C1;
impl PinFunction for Timg12C1 {
    const INE: PinMode = PinMode::IO;
}
pub struct Timg4C0;
impl PinFunction for Timg4C0 {
    const INE: PinMode = PinMode::IO;
}
pub struct Timg4C1;
impl PinFunction for Timg4C1 {
    const INE: PinMode = PinMode::IO;
}
pub struct Timg5C0;
impl PinFunction for Timg5C0 {
    const INE: PinMode = PinMode::IO;
}
pub struct Timg5C1;
impl PinFunction for Timg5C1 {
    const INE: PinMode = PinMode::IO;
}
pub struct Timg8C0;
impl PinFunction for Timg8C0 {
    const INE: PinMode = PinMode::IO;
}
pub struct Timg8C1;
impl PinFunction for Timg8C1 {
    const INE: PinMode = PinMode::IO;
}
pub struct Timg8Idx;
impl PinFunction for Timg8Idx {
    const INE: PinMode = PinMode::I;
}
pub struct Uart0Cts;
impl PinFunction for Uart0Cts {
    const INE: PinMode = PinMode::I;
}
pub struct Uart0Rts;
impl PinFunction for Uart0Rts {
    const INE: PinMode = PinMode::O;
}
pub struct Uart0Rx;
impl PinFunction for Uart0Rx {
    const INE: PinMode = PinMode::I;
}
pub struct Uart0Tx;
impl PinFunction for Uart0Tx {
    const INE: PinMode = PinMode::O;
}
pub struct Uart1Cts;
impl PinFunction for Uart1Cts {
    const INE: PinMode = PinMode::I;
}
pub struct Uart1Rts;
impl PinFunction for Uart1Rts {
    const INE: PinMode = PinMode::O;
}
pub struct Uart1Rx;
impl PinFunction for Uart1Rx {
    const INE: PinMode = PinMode::I;
}
pub struct Uart1Tx;
impl PinFunction for Uart1Tx {
    const INE: PinMode = PinMode::O;
}
pub struct Uart2Cts;
impl PinFunction for Uart2Cts {
    const INE: PinMode = PinMode::I;
}
pub struct Uart2Rts;
impl PinFunction for Uart2Rts {
    const INE: PinMode = PinMode::O;
}
pub struct Uart2Rx;
impl PinFunction for Uart2Rx {
    const INE: PinMode = PinMode::I;
}
pub struct Uart2Tx;
impl PinFunction for Uart2Tx {
    const INE: PinMode = PinMode::O;
}
pub struct Uart3Cts;
impl PinFunction for Uart3Cts {
    const INE: PinMode = PinMode::I;
}
pub struct Uart3Rts;
impl PinFunction for Uart3Rts {
    const INE: PinMode = PinMode::O;
}
pub struct Uart3Rx;
impl PinFunction for Uart3Rx {
    const INE: PinMode = PinMode::I;
}
pub struct Uart3Tx;
impl PinFunction for Uart3Tx {
    const INE: PinMode = PinMode::O;
}
pub struct Uart4Cts;
impl PinFunction for Uart4Cts {
    const INE: PinMode = PinMode::I;
}
pub struct Uart4Rts;
impl PinFunction for Uart4Rts {
    const INE: PinMode = PinMode::O;
}
pub struct Uart4Rx;
impl PinFunction for Uart4Rx {
    const INE: PinMode = PinMode::I;
}
pub struct Uart4Tx;
impl PinFunction for Uart4Tx {
    const INE: PinMode = PinMode::O;
}

pub struct PA0;
impl Pin<0> for PA0 {}
pub struct PA1;
impl Pin<1> for PA1 {}
pub struct PA28;
impl Pin<2> for PA28 {}
pub struct PA29;
impl Pin<3> for PA29 {}
pub struct PA30;
impl Pin<4> for PA30 {}
pub struct PA2;
impl Pin<6> for PA2 {}
pub struct PA3;
impl Pin<7> for PA3 {}
pub struct PA4;
impl Pin<8> for PA4 {}
pub struct PA5;
impl Pin<9> for PA5 {}
pub struct PA6;
impl Pin<10> for PA6 {}
pub struct PB0;
impl Pin<11> for PB0 {}
pub struct PB1;
impl Pin<12> for PB1 {}
pub struct PA7;
impl Pin<13> for PA7 {}
pub struct PB2;
impl Pin<14> for PB2 {}
pub struct PB3;
impl Pin<15> for PB3 {}
pub struct PB4;
impl Pin<16> for PB4 {}
pub struct PB5;
impl Pin<17> for PB5 {}
pub struct PA8;
impl Pin<18> for PA8 {}
pub struct PA9;
impl Pin<19> for PA9 {}
pub struct PB28;
impl Pin<20> for PB28 {}
pub struct PB29;
impl Pin<21> for PB29 {}
pub struct PB30;
impl Pin<22> for PB30 {}
pub struct PB31;
impl Pin<23> for PB31 {}
pub struct PA10;
impl Pin<24> for PA10 {}
pub struct PA11;
impl Pin<25> for PA11 {}
pub struct PB6;
impl Pin<26> for PB6 {}
pub struct PB7;
impl Pin<27> for PB7 {}
pub struct PB8;
impl Pin<28> for PB8 {}
pub struct PB9;
impl Pin<29> for PB9 {}
pub struct PB10;
impl Pin<30> for PB10 {}
pub struct PB11;
impl Pin<31> for PB11 {}
pub struct PB12;
impl Pin<32> for PB12 {}
pub struct PB13;
impl Pin<33> for PB13 {}
pub struct PB14;
impl Pin<34> for PB14 {}
pub struct PB15;
impl Pin<35> for PB15 {}
pub struct PB16;
impl Pin<36> for PB16 {}
pub struct PA12;
impl Pin<37> for PA12 {}
pub struct PA13;
impl Pin<38> for PA13 {}
pub struct PA14;
impl Pin<39> for PA14 {}
pub struct PA15;
impl Pin<40> for PA15 {}
pub struct PA16;
impl Pin<41> for PA16 {}
pub struct PC0;
impl Pin<42> for PC0 {}
pub struct PC1;
impl Pin<43> for PC1 {}
pub struct PC2;
impl Pin<44> for PC2 {}
pub struct PC3;
impl Pin<45> for PC3 {}
pub struct PC4;
impl Pin<46> for PC4 {}
pub struct PC5;
impl Pin<47> for PC5 {}
pub struct PA17;
impl Pin<48> for PA17 {}
pub struct PA18;
impl Pin<49> for PA18 {}
pub struct PA19;
impl Pin<50> for PA19 {}
pub struct PA20;
impl Pin<51> for PA20 {}
pub struct PB17;
impl Pin<52> for PB17 {}
pub struct PB18;
impl Pin<53> for PB18 {}
pub struct PB19;
impl Pin<54> for PB19 {}
pub struct PA21;
impl Pin<55> for PA21 {}
pub struct PA22;
impl Pin<56> for PA22 {}
pub struct PC6;
impl Pin<57> for PC6 {}
pub struct PC7;
impl Pin<58> for PC7 {}
pub struct PC8;
impl Pin<59> for PC8 {}
pub struct PC9;
impl Pin<60> for PC9 {}
pub struct PB20;
impl Pin<61> for PB20 {}
pub struct PB21;
impl Pin<62> for PB21 {}
pub struct PB22;
impl Pin<63> for PB22 {}
pub struct PB23;
impl Pin<64> for PB23 {}
pub struct PB24;
impl Pin<65> for PB24 {}
pub struct PA23;
impl Pin<66> for PA23 {}
pub struct PA24;
impl Pin<67> for PA24 {}
pub struct PA25;
impl Pin<68> for PA25 {}
pub struct PB25;
impl Pin<69> for PB25 {}
pub struct PB26;
impl Pin<70> for PB26 {}
pub struct PB27;
impl Pin<71> for PB27 {}
pub struct PA26;
impl Pin<72> for PA26 {}
pub struct PA27;
impl Pin<73> for PA27 {}

impl Supports<ClkOut, 4> for PB11 {}
impl Supports<ClkOut, 8> for PA22 {}
impl Supports<ClkOut, 6> for PA14 {}
impl Supports<ClkOut, 3> for PA7 {}
impl Supports<ClkOut, 6> for PA9 {}
impl Supports<ClkOut, 6> for PA10 {}
impl Supports<ClkOut, 6> for PA27 {}
impl Supports<Comp0Out, 9> for PA27 {}
impl Supports<Comp0Out, 7> for PB25 {}
impl Supports<Comp0Out, 2> for PB19 {}
impl Supports<Comp0Out, 7> for PB26 {}
impl Supports<Comp0Out, 2> for PB27 {}
impl Supports<Comp0Out, 4> for PB10 {}
impl Supports<Comp0Out, 6> for PB8 {}
impl Supports<Comp0Out, 2> for PA7 {}
impl Supports<Comp0Out, 5> for PB23 {}
impl Supports<Comp0Out, 6> for PA3 {}
impl Supports<Comp0Out, 7> for PA25 {}
impl Supports<Comp0Out, 2> for PA16 {}
impl Supports<Comp0Out, 6> for PA11 {}
impl Supports<Comp0Out, 4> for PA12 {}
impl Supports<FccIn, 7> for PA16 {}
impl Supports<FccIn, 8> for PB25 {}
impl Supports<FccIn, 6> for PA5 {}
impl Supports<FccIn, 8> for PB26 {}
impl Supports<FccIn, 6> for PA12 {}
impl Supports<FccIn, 6> for PA0 {}
impl Supports<FccIn, 10> for PA7 {}
impl Supports<Gpioa0, 1> for PA0 {}
impl Supports<Gpioa1, 1> for PA1 {}
impl Supports<Gpioa10, 1> for PA10 {}
impl Supports<Gpioa11, 1> for PA11 {}
impl Supports<Gpioa12, 1> for PA12 {}
impl Supports<Gpioa13, 1> for PA13 {}
impl Supports<Gpioa14, 1> for PA14 {}
impl Supports<Gpioa15, 1> for PA15 {}
impl Supports<Gpioa16, 1> for PA16 {}
impl Supports<Gpioa17, 1> for PA17 {}
impl Supports<Gpioa18, 1> for PA18 {}
impl Supports<Gpioa19, 1> for PA19 {}
impl Supports<Gpioa2, 1> for PA2 {}
impl Supports<Gpioa20, 1> for PA20 {}
impl Supports<Gpioa21, 1> for PA21 {}
impl Supports<Gpioa22, 1> for PA22 {}
impl Supports<Gpioa23, 1> for PA23 {}
impl Supports<Gpioa24, 1> for PA24 {}
impl Supports<Gpioa25, 1> for PA25 {}
impl Supports<Gpioa26, 1> for PA26 {}
impl Supports<Gpioa27, 1> for PA27 {}
impl Supports<Gpioa28, 1> for PA28 {}
impl Supports<Gpioa29, 1> for PA29 {}
impl Supports<Gpioa3, 1> for PA3 {}
impl Supports<Gpioa30, 1> for PA30 {}
impl Supports<Gpioa4, 1> for PA4 {}
impl Supports<Gpioa5, 1> for PA5 {}
impl Supports<Gpioa6, 1> for PA6 {}
impl Supports<Gpioa7, 1> for PA7 {}
impl Supports<Gpioa8, 1> for PA8 {}
impl Supports<Gpioa9, 1> for PA9 {}
impl Supports<Gpiob0, 1> for PB0 {}
impl Supports<Gpiob1, 1> for PB1 {}
impl Supports<Gpiob10, 1> for PB10 {}
impl Supports<Gpiob11, 1> for PB11 {}
impl Supports<Gpiob12, 1> for PB12 {}
impl Supports<Gpiob13, 1> for PB13 {}
impl Supports<Gpiob14, 1> for PB14 {}
impl Supports<Gpiob15, 1> for PB15 {}
impl Supports<Gpiob16, 1> for PB16 {}
impl Supports<Gpiob17, 1> for PB17 {}
impl Supports<Gpiob18, 1> for PB18 {}
impl Supports<Gpiob19, 1> for PB19 {}
impl Supports<Gpiob2, 1> for PB2 {}
impl Supports<Gpiob20, 1> for PB20 {}
impl Supports<Gpiob21, 1> for PB21 {}
impl Supports<Gpiob22, 1> for PB22 {}
impl Supports<Gpiob23, 1> for PB23 {}
impl Supports<Gpiob24, 1> for PB24 {}
impl Supports<Gpiob25, 1> for PB25 {}
impl Supports<Gpiob26, 1> for PB26 {}
impl Supports<Gpiob27, 1> for PB27 {}
impl Supports<Gpiob28, 1> for PB28 {}
impl Supports<Gpiob29, 1> for PB29 {}
impl Supports<Gpiob3, 1> for PB3 {}
impl Supports<Gpiob30, 1> for PB30 {}
impl Supports<Gpiob31, 1> for PB31 {}
impl Supports<Gpiob4, 1> for PB4 {}
impl Supports<Gpiob5, 1> for PB5 {}
impl Supports<Gpiob6, 1> for PB6 {}
impl Supports<Gpiob7, 1> for PB7 {}
impl Supports<Gpiob8, 1> for PB8 {}
impl Supports<Gpiob9, 1> for PB9 {}
impl Supports<Gpioc0, 1> for PC0 {}
impl Supports<Gpioc1, 1> for PC1 {}
impl Supports<Gpioc2, 1> for PC2 {}
impl Supports<Gpioc3, 1> for PC3 {}
impl Supports<Gpioc4, 1> for PC4 {}
impl Supports<Gpioc5, 1> for PC5 {}
impl Supports<Gpioc6, 1> for PC6 {}
impl Supports<Gpioc7, 1> for PC7 {}
impl Supports<Gpioc8, 1> for PC8 {}
impl Supports<Gpioc9, 1> for PC9 {}
impl Supports<HfclkIn, 10> for PA8 {}
impl Supports<HfclkIn, 10> for PB2 {}
impl Supports<HfclkIn, 6> for PA6 {}
impl Supports<I2C0Scl, 3> for PA1 {}
impl Supports<I2C0Scl, 9> for PA22 {}
impl Supports<I2C0Scl, 4> for PB21 {}
impl Supports<I2C0Scl, 4> for PA11 {}
impl Supports<I2C0Scl, 4> for PB17 {}
impl Supports<I2C0Scl, 4> for PA9 {}
impl Supports<I2C0Scl, 4> for PB0 {}
impl Supports<I2C0Sda, 4> for PA10 {}
impl Supports<I2C0Sda, 3> for PA0 {}
impl Supports<I2C0Sda, 4> for PA8 {}
impl Supports<I2C0Sda, 3> for PA28 {}
impl Supports<I2C0Sda, 4> for PB22 {}
impl Supports<I2C0Sda, 4> for PB1 {}
impl Supports<I2C0Sda, 4> for PB18 {}
impl Supports<I2C0Sda, 9> for PB20 {}
impl Supports<I2C1Scl, 4> for PB2 {}
impl Supports<I2C1Scl, 2> for PA29 {}
impl Supports<I2C1Scl, 8> for PA11 {}
impl Supports<I2C1Scl, 4> for PA6 {}
impl Supports<I2C1Scl, 4> for PA4 {}
impl Supports<I2C1Scl, 4> for PA15 {}
impl Supports<I2C1Scl, 4> for PA17 {}
impl Supports<I2C1Scl, 4> for PA20 {}
impl Supports<I2C1Sda, 4> for PA19 {}
impl Supports<I2C1Sda, 4> for PA18 {}
impl Supports<I2C1Sda, 4> for PA16 {}
impl Supports<I2C1Sda, 4> for PA3 {}
impl Supports<I2C1Sda, 4> for PB3 {}
impl Supports<I2C1Sda, 8> for PA10 {}
impl Supports<I2C1Sda, 2> for PA30 {}
impl Supports<I2C1Sda, 4> for PA5 {}
impl Supports<I2C2Scl, 2> for PB28 {}
impl Supports<I2C2Scl, 4> for PB8 {}
impl Supports<I2C2Scl, 6> for PA15 {}
impl Supports<I2C2Scl, 4> for PB6 {}
impl Supports<I2C2Scl, 4> for PA23 {}
impl Supports<I2C2Scl, 6> for PA29 {}
impl Supports<I2C2Scl, 2> for PC2 {}
impl Supports<I2C2Scl, 7> for PB15 {}
impl Supports<I2C2Sda, 2> for PC3 {}
impl Supports<I2C2Sda, 6> for PA16 {}
impl Supports<I2C2Sda, 4> for PB7 {}
impl Supports<I2C2Sda, 2> for PB29 {}
impl Supports<I2C2Sda, 7> for PB16 {}
impl Supports<I2C2Sda, 4> for PA24 {}
impl Supports<I2C2Sda, 4> for PB9 {}
impl Supports<I2C2Sda, 6> for PA30 {}
impl Supports<Lcden, 10> for PA18 {}
impl Supports<Lcden, 8> for PB9 {}
impl Supports<Lcden, 9> for PA15 {}
impl Supports<Lcdlfclk, 10> for PB18 {}
impl Supports<Lcdlfclk, 8> for PB7 {}
impl Supports<Lcdlfclk, 10> for PA17 {}
impl Supports<Lcdson, 8> for PB8 {}
impl Supports<Lcdson, 9> for PA16 {}
impl Supports<Lcdson, 10> for PB17 {}
impl Supports<LfclkIn, 6> for PA4 {}
impl Supports<RtcOut, 8> for PA9 {}
impl Supports<RtcOut, 6> for PA13 {}
impl Supports<RtcOut, 8> for PA27 {}
impl Supports<Spi0Cs0, 9> for PA18 {}
impl Supports<Spi0Cs0, 3> for PB25 {}
impl Supports<Spi0Cs0, 3> for PC7 {}
impl Supports<Spi0Cs0, 11> for PA4 {}
impl Supports<Spi0Cs0, 3> for PA2 {}
impl Supports<Spi0Cs0, 3> for PA8 {}
impl Supports<Spi0Cs1, 9> for PB6 {}
impl Supports<Spi0Cs1, 3> for PB24 {}
impl Supports<Spi0Cs1, 3> for PA3 {}
impl Supports<Spi0Cs1, 3> for PC6 {}
impl Supports<Spi0Cs1, 9> for PA17 {}
impl Supports<Spi0Cs1, 9> for PA12 {}
impl Supports<Spi0Cs1, 3> for PB26 {}
impl Supports<Spi0Cs2, 2> for PB20 {}
impl Supports<Spi0Cs2, 3> for PA22 {}
impl Supports<Spi0Cs2, 8> for PA30 {}
impl Supports<Spi0Cs2, 9> for PB7 {}
impl Supports<Spi0Cs2, 9> for PA7 {}
impl Supports<Spi0Cs2, 3> for PA24 {}
impl Supports<Spi0Cs2, 9> for PA14 {}
impl Supports<Spi0Cs2, 7> for PB1 {}
impl Supports<Spi0Cs3, 2> for PB24 {}
impl Supports<Spi0Cs3, 7> for PB14 {}
impl Supports<Spi0Cs3, 3> for PA23 {}
impl Supports<Spi0Cs3, 11> for PA3 {}
impl Supports<Spi0Cs3, 10> for PA1 {}
impl Supports<Spi0Cs3, 9> for PA13 {}
impl Supports<Spi0Cs3, 7> for PB0 {}
impl Supports<Spi0Cs3, 3> for PA21 {}
impl Supports<Spi0Cs3, 8> for PA29 {}
impl Supports<Spi0Cs3, 8> for PA8 {}
impl Supports<Spi0Pico, 3> for PB17 {}
impl Supports<Spi0Pico, 11> for PB2 {}
impl Supports<Spi0Pico, 3> for PA9 {}
impl Supports<Spi0Pico, 3> for PA5 {}
impl Supports<Spi0Pico, 3> for PA14 {}
impl Supports<Spi0Poci, 3> for PA10 {}
impl Supports<Spi0Poci, 11> for PA7 {}
impl Supports<Spi0Poci, 3> for PA13 {}
impl Supports<Spi0Poci, 3> for PB19 {}
impl Supports<Spi0Poci, 3> for PA4 {}
impl Supports<Spi0Sck, 3> for PA6 {}
impl Supports<Spi0Sck, 11> for PB3 {}
impl Supports<Spi0Sck, 3> for PA11 {}
impl Supports<Spi0Sck, 3> for PA12 {}
impl Supports<Spi0Sck, 3> for PB18 {}
impl Supports<Spi1Cs0, 3> for PB20 {}
impl Supports<Spi1Cs0, 8> for PA13 {}
impl Supports<Spi1Cs0, 3> for PB6 {}
impl Supports<Spi1Cs0, 3> for PC2 {}
impl Supports<Spi1Cs0, 5> for PA2 {}
impl Supports<Spi1Cs0, 7> for PB13 {}
impl Supports<Spi1Cs0, 3> for PA26 {}
impl Supports<Spi1Cs0, 3> for PB28 {}
impl Supports<Spi1Cs1, 7> for PB17 {}
impl Supports<Spi1Cs1, 8> for PA12 {}
impl Supports<Spi1Cs1, 3> for PA27 {}
impl Supports<Spi1Cs1, 7> for PB12 {}
impl Supports<Spi1Cs1, 10> for PA23 {}
impl Supports<Spi1Cs1, 3> for PC3 {}
impl Supports<Spi1Cs1, 7> for PA21 {}
impl Supports<Spi1Cs1, 3> for PC9 {}
impl Supports<Spi1Cs1, 7> for PB24 {}
impl Supports<Spi1Cs1, 3> for PB27 {}
impl Supports<Spi1Cs2, 10> for PA24 {}
impl Supports<Spi1Cs2, 3> for PB0 {}
impl Supports<Spi1Cs2, 3> for PC4 {}
impl Supports<Spi1Cs2, 7> for PB11 {}
impl Supports<Spi1Cs2, 3> for PC1 {}
impl Supports<Spi1Cs2, 8> for PA14 {}
impl Supports<Spi1Cs2, 3> for PA15 {}
impl Supports<Spi1Cs2, 3> for PC8 {}
impl Supports<Spi1Cs2, 7> for PB18 {}
impl Supports<Spi1Cs3, 3> for PA25 {}
impl Supports<Spi1Cs3, 2> for PB14 {}
impl Supports<Spi1Cs3, 3> for PB1 {}
impl Supports<Spi1Cs3, 10> for PB19 {}
impl Supports<Spi1Cs3, 7> for PB10 {}
impl Supports<Spi1Cs3, 3> for PC5 {}
impl Supports<Spi1Cs3, 3> for PC0 {}
impl Supports<Spi1Pico, 3> for PB30 {}
impl Supports<Spi1Pico, 3> for PB22 {}
impl Supports<Spi1Pico, 3> for PB8 {}
impl Supports<Spi1Pico, 3> for PB15 {}
impl Supports<Spi1Pico, 3> for PA18 {}
impl Supports<Spi1Poci, 3> for PA19 {}
impl Supports<Spi1Poci, 3> for PB14 {}
impl Supports<Spi1Poci, 3> for PB21 {}
impl Supports<Spi1Poci, 3> for PB29 {}
impl Supports<Spi1Poci, 3> for PB7 {}
impl Supports<Spi1Poci, 3> for PA16 {}
impl Supports<Spi1Sck, 3> for PB16 {}
impl Supports<Spi1Sck, 3> for PA20 {}
impl Supports<Spi1Sck, 3> for PA17 {}
impl Supports<Spi1Sck, 3> for PB9 {}
impl Supports<Spi1Sck, 3> for PB23 {}
impl Supports<Spi1Sck, 3> for PB31 {}
impl Supports<Swclk, 2> for PA20 {}
impl Supports<Swdio, 2> for PA19 {}
impl Supports<Tima0C0, 10> for PB3 {}
impl Supports<Tima0C0, 5> for PA21 {}
impl Supports<Tima0C0, 5> for PC6 {}
impl Supports<Tima0C0, 5> for PB14 {}
impl Supports<Tima0C0, 5> for PB8 {}
impl Supports<Tima0C0, 4> for PB26 {}
impl Supports<Tima0C0, 5> for PC2 {}
impl Supports<Tima0C0, 4> for PA0 {}
impl Supports<Tima0C0, 11> for PA2 {}
impl Supports<Tima0C0, 5> for PB28 {}
impl Supports<Tima0C0, 5> for PA8 {}
impl Supports<Tima0C0N, 5> for PC3 {}
impl Supports<Tima0C0N, 5> for PC7 {}
impl Supports<Tima0C0N, 5> for PA22 {}
impl Supports<Tima0C0N, 5> for PB9 {}
impl Supports<Tima0C0N, 4> for PB27 {}
impl Supports<Tima0C0N, 5> for PB29 {}
impl Supports<Tima0C0N, 5> for PA9 {}
impl Supports<Tima0C1, 7> for PA9 {}
impl Supports<Tima0C1, 5> for PC8 {}
impl Supports<Tima0C1, 7> for PA28 {}
impl Supports<Tima0C1, 5> for PB12 {}
impl Supports<Tima0C1, 8> for PA7 {}
impl Supports<Tima0C1, 5> for PB30 {}
impl Supports<Tima0C1, 7> for PA22 {}
impl Supports<Tima0C1, 7> for PB20 {}
impl Supports<Tima0C1, 5> for PC4 {}
impl Supports<Tima0C1, 4> for PA1 {}
impl Supports<Tima0C1, 6> for PB9 {}
impl Supports<Tima0C1, 4> for PB4 {}
impl Supports<Tima0C1, 5> for PA3 {}
impl Supports<Tima0C1N, 6> for PB24 {}
impl Supports<Tima0C1N, 5> for PC5 {}
impl Supports<Tima0C1N, 4> for PB5 {}
impl Supports<Tima0C1N, 5> for PA4 {}
impl Supports<Tima0C1N, 5> for PB31 {}
impl Supports<Tima0C1N, 5> for PB13 {}
impl Supports<Tima0C1N, 5> for PC9 {}
impl Supports<Tima0C1N, 6> for PA25 {}
impl Supports<Tima0C2, 8> for PA3 {}
impl Supports<Tima0C2, 5> for PA15 {}
impl Supports<Tima0C2, 5> for PA7 {}
impl Supports<Tima0C2, 5> for PC0 {}
impl Supports<Tima0C2, 5> for PA10 {}
impl Supports<Tima0C2, 5> for PB0 {}
impl Supports<Tima0C2, 5> for PA19 {}
impl Supports<Tima0C2, 3> for PB12 {}
impl Supports<Tima0C2, 5> for PB17 {}
impl Supports<Tima0C2, 5> for PB20 {}
impl Supports<Tima0C2, 5> for PB4 {}
impl Supports<Tima0C2N, 5> for PB5 {}
impl Supports<Tima0C2N, 5> for PB18 {}
impl Supports<Tima0C2N, 5> for PA11 {}
impl Supports<Tima0C2N, 10> for PA6 {}
impl Supports<Tima0C2N, 5> for PA20 {}
impl Supports<Tima0C2N, 7> for PA2 {}
impl Supports<Tima0C2N, 5> for PC1 {}
impl Supports<Tima0C2N, 5> for PA16 {}
impl Supports<Tima0C2N, 5> for PB1 {}
impl Supports<Tima0C3, 5> for PB24 {}
impl Supports<Tima0C3, 5> for PA23 {}
impl Supports<Tima0C3, 5> for PA12 {}
impl Supports<Tima0C3, 5> for PA25 {}
impl Supports<Tima0C3, 5> for PB26 {}
impl Supports<Tima0C3, 3> for PB13 {}
impl Supports<Tima0C3, 5> for PA17 {}
impl Supports<Tima0C3, 4> for PA28 {}
impl Supports<Tima0C3, 8> for PA4 {}
impl Supports<Tima0C3, 5> for PB2 {}
impl Supports<Tima0C3N, 5> for PA13 {}
impl Supports<Tima0C3N, 5> for PB3 {}
impl Supports<Tima0C3N, 6> for PA26 {}
impl Supports<Tima0C3N, 6> for PA2 {}
impl Supports<Tima0C3N, 5> for PB27 {}
impl Supports<Tima0C3N, 5> for PA24 {}
impl Supports<Tima0C3N, 5> for PA18 {}
impl Supports<TimaFal0, 5> for PA26 {}
impl Supports<TimaFal0, 4> for PC2 {}
impl Supports<TimaFal0, 5> for PA28 {}
impl Supports<TimaFal0, 8> for PA2 {}
impl Supports<TimaFal0, 10> for PA11 {}
impl Supports<TimaFal0, 4> for PB25 {}
impl Supports<TimaFal0, 4> for PB23 {}
impl Supports<TimaFal0, 8> for PA6 {}
impl Supports<TimaFal0, 4> for PB28 {}
impl Supports<TimaFal0, 7> for PA8 {}
impl Supports<TimaFal1, 8> for PA5 {}
impl Supports<TimaFal1, 5> for PA0 {}
impl Supports<TimaFal1, 10> for PA10 {}
impl Supports<TimaFal1, 4> for PB29 {}
impl Supports<TimaFal1, 4> for PC3 {}
impl Supports<TimaFal1, 5> for PB25 {}
impl Supports<TimaFal1, 9> for PA2 {}
impl Supports<TimaFal1, 4> for PB12 {}
impl Supports<TimaFal1, 6> for PB20 {}
impl Supports<TimaFal2, 4> for PC4 {}
impl Supports<TimaFal2, 6> for PB25 {}
impl Supports<TimaFal2, 5> for PA1 {}
impl Supports<TimaFal2, 6> for PA8 {}
impl Supports<TimaFal2, 8> for PB6 {}
impl Supports<TimaFal2, 4> for PB30 {}
impl Supports<TimaFal2, 5> for PA27 {}
impl Supports<Timg0C0, 9> for PA0 {}
impl Supports<Timg0C0, 6> for PB28 {}
impl Supports<Timg0C0, 6> for PA19 {}
impl Supports<Timg0C0, 2> for PB10 {}
impl Supports<Timg0C0, 6> for PB4 {}
impl Supports<Timg0C0, 7> for PA10 {}
impl Supports<Timg0C0, 6> for PC2 {}
impl Supports<Timg0C0, 6> for PB0 {}
impl Supports<Timg0C0, 7> for PA12 {}
impl Supports<Timg0C0, 5> for PA5 {}
impl Supports<Timg0C0, 9> for PA23 {}
impl Supports<Timg0C0, 6> for PB17 {}
impl Supports<Timg0C1, 9> for PA1 {}
impl Supports<Timg0C1, 6> for PB29 {}
impl Supports<Timg0C1, 6> for PB18 {}
impl Supports<Timg0C1, 5> for PA6 {}
impl Supports<Timg0C1, 7> for PA11 {}
impl Supports<Timg0C1, 9> for PA24 {}
impl Supports<Timg0C1, 2> for PB11 {}
impl Supports<Timg0C1, 6> for PC3 {}
impl Supports<Timg0C1, 6> for PB5 {}
impl Supports<Timg0C1, 6> for PB1 {}
impl Supports<Timg0C1, 6> for PA20 {}
impl Supports<Timg0C1, 7> for PA13 {}
impl Supports<Timg12C0, 4> for PB20 {}
impl Supports<Timg12C0, 8> for PA0 {}
impl Supports<Timg12C0, 9> for PA10 {}
impl Supports<Timg12C0, 8> for PA15 {}
impl Supports<Timg12C0, 10> for PB6 {}
impl Supports<Timg12C0, 9> for PB2 {}
impl Supports<Timg12C0, 8> for PA17 {}
impl Supports<Timg12C0, 5> for PA14 {}
impl Supports<Timg12C0, 4> for PB13 {}
impl Supports<Timg12C1, 9> for PA11 {}
impl Supports<Timg12C1, 10> for PB7 {}
impl Supports<Timg12C1, 4> for PB14 {}
impl Supports<Timg12C1, 8> for PA18 {}
impl Supports<Timg12C1, 8> for PA16 {}
impl Supports<Timg12C1, 7> for PA14 {}
impl Supports<Timg12C1, 8> for PA1 {}
impl Supports<Timg12C1, 4> for PB24 {}
impl Supports<Timg12C1, 9> for PB3 {}
impl Supports<Timg12C1, 4> for PA25 {}
impl Supports<Timg4C0, 6> for PB30 {}
impl Supports<Timg4C0, 7> for PA5 {}
impl Supports<Timg4C0, 7> for PB6 {}
impl Supports<Timg4C0, 7> for PB4 {}
impl Supports<Timg4C0, 6> for PA21 {}
impl Supports<Timg4C0, 9> for PB17 {}
impl Supports<Timg4C0, 6> for PC4 {}
impl Supports<Timg4C0, 7> for PB8 {}
impl Supports<Timg4C0, 5> for PA29 {}
impl Supports<Timg4C0, 6> for PB26 {}
impl Supports<Timg4C0, 5> for PB10 {}
impl Supports<Timg4C0, 10> for PA25 {}
impl Supports<Timg4C0, 7> for PB2 {}
impl Supports<Timg4C1, 7> for PB5 {}
impl Supports<Timg4C1, 6> for PA22 {}
impl Supports<Timg4C1, 7> for PB9 {}
impl Supports<Timg4C1, 6> for PB27 {}
impl Supports<Timg4C1, 9> for PB18 {}
impl Supports<Timg4C1, 7> for PB3 {}
impl Supports<Timg4C1, 7> for PA6 {}
impl Supports<Timg4C1, 6> for PB31 {}
impl Supports<Timg4C1, 6> for PC5 {}
impl Supports<Timg4C1, 7> for PB7 {}
impl Supports<Timg4C1, 5> for PA30 {}
impl Supports<Timg4C1, 5> for PB11 {}
impl Supports<Timg4C1, 10> for PA26 {}
impl Supports<Timg5C0, 6> for PA28 {}
impl Supports<Timg5C0, 7> for PA26 {}
impl Supports<Timg5C0, 7> for PA3 {}
impl Supports<Timg5C0, 9> for PA9 {}
impl Supports<Timg5C0, 6> for PA17 {}
impl Supports<Timg5C0, 6> for PB15 {}
impl Supports<Timg5C0, 7> for PA23 {}
impl Supports<Timg5C0, 4> for PC8 {}
impl Supports<Timg5C1, 4> for PA2 {}
impl Supports<Timg5C1, 4> for PC9 {}
impl Supports<Timg5C1, 6> for PB19 {}
impl Supports<Timg5C1, 6> for PA18 {}
impl Supports<Timg5C1, 7> for PA4 {}
impl Supports<Timg5C1, 7> for PA27 {}
impl Supports<Timg5C1, 9> for PA8 {}
impl Supports<Timg5C1, 7> for PA7 {}
impl Supports<Timg5C1, 6> for PB16 {}
impl Supports<Timg5C1, 7> for PA24 {}
impl Supports<Timg8C0, 7> for PA1 {}
impl Supports<Timg8C0, 3> for PB10 {}
impl Supports<Timg8C0, 4> for PA26 {}
impl Supports<Timg8C0, 4> for PC0 {}
impl Supports<Timg8C0, 5> for PB21 {}
impl Supports<Timg8C0, 2> for PA3 {}
impl Supports<Timg8C0, 4> for PC6 {}
impl Supports<Timg8C0, 4> for PA29 {}
impl Supports<Timg8C0, 7> for PA17 {}
impl Supports<Timg8C0, 5> for PB15 {}
impl Supports<Timg8C0, 4> for PA7 {}
impl Supports<Timg8C0, 2> for PA5 {}
impl Supports<Timg8C0, 5> for PB6 {}
impl Supports<Timg8C0, 10> for PA21 {}
impl Supports<Timg8C0, 6> for PA23 {}
impl Supports<Timg8C1, 2> for PA6 {}
impl Supports<Timg8C1, 5> for PB7 {}
impl Supports<Timg8C1, 7> for PA0 {}
impl Supports<Timg8C1, 2> for PA4 {}
impl Supports<Timg8C1, 4> for PA27 {}
impl Supports<Timg8C1, 5> for PB22 {}
impl Supports<Timg8C1, 4> for PC7 {}
impl Supports<Timg8C1, 4> for PC1 {}
impl Supports<Timg8C1, 7> for PA18 {}
impl Supports<Timg8C1, 2> for PA2 {}
impl Supports<Timg8C1, 5> for PB16 {}
impl Supports<Timg8C1, 6> for PA24 {}
impl Supports<Timg8C1, 4> for PB19 {}
impl Supports<Timg8C1, 3> for PB11 {}
impl Supports<Timg8C1, 10> for PA22 {}
impl Supports<Timg8C1, 4> for PA30 {}
impl Supports<Timg8Idx, 4> for PB31 {}
impl Supports<Timg8Idx, 7> for PB19 {}
impl Supports<Timg8Idx, 7> for PA15 {}
impl Supports<Timg8Idx, 6> for PA1 {}
impl Supports<Timg8Idx, 6> for PB14 {}
impl Supports<Timg8Idx, 4> for PC5 {}
impl Supports<Timg8Idx, 6> for PA7 {}
impl Supports<Uart0Cts, 2> for PB25 {}
impl Supports<Uart0Cts, 2> for PA14 {}
impl Supports<Uart0Cts, 11> for PA9 {}
impl Supports<Uart0Cts, 5> for PB19 {}
impl Supports<Uart0Cts, 7> for PA29 {}
impl Supports<Uart0Cts, 9> for PA5 {}
impl Supports<Uart0Rts, 11> for PA8 {}
impl Supports<Uart0Rts, 2> for PB26 {}
impl Supports<Uart0Rts, 2> for PA15 {}
impl Supports<Uart0Rts, 7> for PA30 {}
impl Supports<Uart0Rts, 9> for PA6 {}
impl Supports<Uart0Rx, 2> for PA11 {}
impl Supports<Uart0Rx, 2> for PA1 {}
impl Supports<Uart0Rx, 2> for PB1 {}
impl Supports<Uart0Tx, 2> for PA0 {}
impl Supports<Uart0Tx, 2> for PA28 {}
impl Supports<Uart0Tx, 2> for PA10 {}
impl Supports<Uart0Tx, 2> for PB0 {}
impl Supports<Uart1Cts, 6> for PB2 {}
impl Supports<Uart1Cts, 2> for PB30 {}
impl Supports<Uart1Cts, 11> for PA12 {}
impl Supports<Uart1Cts, 2> for PB23 {}
impl Supports<Uart1Cts, 4> for PA21 {}
impl Supports<Uart1Cts, 2> for PB8 {}
impl Supports<Uart1Rts, 4> for PA22 {}
impl Supports<Uart1Rts, 11> for PA13 {}
impl Supports<Uart1Rts, 6> for PB3 {}
impl Supports<Uart1Rts, 2> for PB9 {}
impl Supports<Uart1Rts, 2> for PB31 {}
impl Supports<Uart1Rx, 10> for PA4 {}
impl Supports<Uart1Rx, 2> for PA18 {}
impl Supports<Uart1Rx, 2> for PB5 {}
impl Supports<Uart1Rx, 11> for PA6 {}
impl Supports<Uart1Rx, 6> for PB22 {}
impl Supports<Uart1Rx, 2> for PC1 {}
impl Supports<Uart1Rx, 2> for PB7 {}
impl Supports<Uart1Rx, 2> for PA9 {}
impl Supports<Uart1Tx, 2> for PC0 {}
impl Supports<Uart1Tx, 2> for PB6 {}
impl Supports<Uart1Tx, 2> for PA17 {}
impl Supports<Uart1Tx, 11> for PA5 {}
impl Supports<Uart1Tx, 2> for PA8 {}
impl Supports<Uart1Tx, 2> for PB4 {}
impl Supports<Uart1Tx, 10> for PA3 {}
impl Supports<Uart1Tx, 6> for PB21 {}
impl Supports<Uart2Cts, 10> for PA16 {}
impl Supports<Uart2Cts, 8> for PA21 {}
impl Supports<Uart2Cts, 9> for PA3 {}
impl Supports<Uart2Cts, 8> for PA25 {}
impl Supports<Uart2Cts, 8> for PB19 {}
impl Supports<Uart2Cts, 3> for PA30 {}
impl Supports<Uart2Cts, 6> for PB6 {}
impl Supports<Uart2Cts, 3> for PB2 {}
impl Supports<Uart2Cts, 10> for PA12 {}
impl Supports<Uart2Rts, 10> for PA15 {}
impl Supports<Uart2Rts, 6> for PB7 {}
impl Supports<Uart2Rts, 3> for PB3 {}
impl Supports<Uart2Rts, 9> for PA4 {}
impl Supports<Uart2Rts, 8> for PB20 {}
impl Supports<Uart2Rts, 8> for PB24 {}
impl Supports<Uart2Rts, 3> for PA29 {}
impl Supports<Uart2Rts, 8> for PA26 {}
impl Supports<Uart2Rx, 2> for PB18 {}
impl Supports<Uart2Rx, 2> for PA24 {}
impl Supports<Uart2Rx, 2> for PB16 {}
impl Supports<Uart2Rx, 2> for PA22 {}
impl Supports<Uart2Rx, 10> for PA14 {}
impl Supports<Uart2Rx, 8> for PB3 {}
impl Supports<Uart2Tx, 10> for PA13 {}
impl Supports<Uart2Tx, 2> for PA21 {}
impl Supports<Uart2Tx, 2> for PB17 {}
impl Supports<Uart2Tx, 2> for PB15 {}
impl Supports<Uart2Tx, 2> for PA23 {}
impl Supports<Uart2Tx, 8> for PB2 {}
impl Supports<Uart3Cts, 4> for PB15 {}
impl Supports<Uart3Cts, 3> for PB4 {}
impl Supports<Uart3Cts, 2> for PC4 {}
impl Supports<Uart3Cts, 8> for PA23 {}
impl Supports<Uart3Cts, 2> for PA12 {}
impl Supports<Uart3Cts, 2> for PC8 {}
impl Supports<Uart3Rts, 8> for PA24 {}
impl Supports<Uart3Rts, 3> for PB5 {}
impl Supports<Uart3Rts, 4> for PB16 {}
impl Supports<Uart3Rts, 2> for PA13 {}
impl Supports<Uart3Rts, 2> for PC5 {}
impl Supports<Uart3Rts, 2> for PC9 {}
impl Supports<Uart3Rx, 2> for PC7 {}
impl Supports<Uart3Rx, 9> for PA26 {}
impl Supports<Uart3Rx, 4> for PA13 {}
impl Supports<Uart3Rx, 2> for PB13 {}
impl Supports<Uart3Rx, 2> for PB3 {}
impl Supports<Uart3Rx, 2> for PA25 {}
impl Supports<Uart3Rx, 2> for PA27 {}
impl Supports<Uart3Tx, 4> for PA14 {}
impl Supports<Uart3Tx, 2> for PB2 {}
impl Supports<Uart3Tx, 9> for PA25 {}
impl Supports<Uart3Tx, 2> for PC6 {}
impl Supports<Uart3Tx, 2> for PB12 {}
impl Supports<Uart3Tx, 2> for PA26 {}
impl Supports<Uart4Cts, 6> for PB12 {}
impl Supports<Uart4Cts, 10> for PA2 {}
impl Supports<Uart4Cts, 9> for PB19 {}
impl Supports<Uart4Rts, 6> for PB13 {}
impl Supports<Uart4Rts, 9> for PA21 {}
impl Supports<Uart4Rts, 10> for PA5 {}
impl Supports<Uart4Rts, 10> for PA9 {}
impl Supports<Uart4Rx, 8> for PB18 {}
impl Supports<Uart4Rx, 6> for PB11 {}
impl Supports<Uart4Rx, 2> for PB22 {}
impl Supports<Uart4Tx, 8> for PB17 {}
impl Supports<Uart4Tx, 2> for PB21 {}
impl Supports<Uart4Tx, 6> for PB10 {}
