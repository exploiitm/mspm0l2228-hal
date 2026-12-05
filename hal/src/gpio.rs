use core::cell::UnsafeCell;
use core::convert::Infallible;
use core::marker::PhantomData;

use embedded_hal::digital::{
    ErrorType, InputPin as InputPinHal, OutputPin as OutputPinHal,
};
use paste::paste;
use seq_macro::seq;

use crate::pac;
use crate::iomux::{self, Iomux, Pin as IomuxPin, PinFunction, Supports};

struct PortSlot<T>(UnsafeCell<Option<T>>);

// Safety: written once from `init`, before any pin proxy is used.
// Each pin bit has a single proxy, and set/clear registers are bit-atomic.
unsafe impl<T> Sync for PortSlot<T> {}

impl<T> PortSlot<T> {
    const fn new() -> Self {
        Self(UnsafeCell::new(None))
    }

    fn init(&self, value: T) {
        let slot = unsafe { &mut *self.0.get() };
        if slot.is_some() {
            panic!("gpio port already initialized");
        }
        *slot = Some(value);
    }

    fn get(&self) -> &T {
        unsafe { (*self.0.get()).as_ref() }.expect("gpio port not initialized")
    }
}

static GPIOA: PortSlot<pac::Gpioa> = PortSlot::new();
static GPIOB: PortSlot<pac::Gpiob> = PortSlot::new();
static GPIOC: PortSlot<pac::Gpioc> = PortSlot::new();

pub struct Unconfigured;
pub struct Input;
pub struct Output;

/// Ownership proxy for one physical pin
/// `F` is the existing `GpioxN` function type
/// `MODE` is the only direction it can be used in
/// PINCM and PF come from `IomuxPin` and `Supports`.
pub struct Pin<P, F, MODE> {
    _pin: P,
    _func: PhantomData<F>,
    _mode: PhantomData<MODE>,
}

// Annoying N based functions
trait GpioSignal: PinFunction {
    fn doe_set();
    fn doe_clr();
    fn dout_set();
    fn dout_clr();
    fn din_is_high() -> bool;
}

macro_rules! gpio_signals {
    ($name:ident, $slot:ident, $prefix:ident, $end:literal) => {
        seq!(N in 0..$end {
            paste! {
                impl GpioSignal for iomux::[<$name N>] {
                    fn doe_set() {
                        $slot.get().[<$prefix _doeset31_0>]().write(|w| unsafe {
                            w.bits(1u32 << N)
                        });
                    }

                    fn doe_clr() {
                        $slot.get().[<$prefix _doeclr31_0>]().write(|w| unsafe {
                            w.bits(1u32 << N)
                        });
                    }

                    fn dout_set() {
                        $slot.get().[<$prefix _doutset31_0>]().write(|w| unsafe {
                            w.bits(1u32 << N)
                        });
                    }

                    fn dout_clr() {
                        $slot.get().[<$prefix _doutclr31_0>]().write(|w| unsafe {
                            w.bits(1u32 << N)
                        });
                    }

                    fn din_is_high() -> bool {
                        ($slot.get().[<$prefix _din31_0>]().read().bits() & (1u32 << N)) != 0
                    }
                }
            }
        });
    };
}

gpio_signals!(Gpioa, GPIOA, gpioa, 31);
gpio_signals!(Gpiob, GPIOB, gpiob, 32);
gpio_signals!(Gpioc, GPIOC, gpioc, 10);

macro_rules! enable_port {
    ($gpio:expr, $prefix:ident) => {
        paste! {
            $gpio.[<$prefix _gprcm>](0).[<$prefix _rstctl>]().write(|w| {
                w.resetassert().assert();
                w.resetstkyclr().clr();
                w.key_unlock().unlock()
            });
            $gpio.[<$prefix _gprcm>](0).[<$prefix _pwren>]().write(|w| {
                w.enable().enable();
                w.key_unlock().unlock()
            });
        }
    };
}

pub fn init(gpioa: pac::Gpioa, gpiob: pac::Gpiob, gpioc: pac::Gpioc) {
    enable_port!(gpioa, gpioa);
    enable_port!(gpiob, gpiob);
    enable_port!(gpioc, gpioc);
    GPIOA.init(gpioa);
    GPIOB.init(gpiob);
    GPIOC.init(gpioc);
}

impl<P> Pin<P, (), Unconfigured> {
    pub const fn new(pin: P) -> Self {
        Self {
            _pin: pin,
            _func: PhantomData,
            _mode: PhantomData,
        }
    }
}

#[allow(private_bounds)]
impl<P> Pin<P, (), Unconfigured> {
    pub fn into_output<F, const PINCM: usize, const PF: u8>(
        self,
        iomux: &Iomux,
        _signal: F,
    ) -> Pin<P, F, Output>
    where
        P: IomuxPin<PINCM> + Supports<F, PF>,
        F: GpioSignal,
    {
        iomux.set::<P, F, PINCM, PF>(&self._pin);
        F::doe_set();
        Pin {
            _pin: self._pin,
            _func: PhantomData,
            _mode: PhantomData,
        }
    }

    pub fn into_input<F, const PINCM: usize, const PF: u8>(
        self,
        iomux: &Iomux,
        _signal: F,
    ) -> Pin<P, F, Input>
    where
        P: IomuxPin<PINCM> + Supports<F, PF>,
        F: GpioSignal,
    {
        iomux.set::<P, F, PINCM, PF>(&self._pin);
        iomux.in_ena(PINCM);
        F::doe_clr();
        Pin {
            _pin: self._pin,
            _func: PhantomData,
            _mode: PhantomData,
        }
    }
}

#[allow(private_bounds)]
impl<P, F> Pin<P, F, Output>
where
    F: GpioSignal,
{
    pub fn set_high(&self) {
        F::dout_set();
    }

    pub fn set_low(&self) {
        F::dout_clr();
    }

    pub fn into_input<const PINCM: usize, const PF: u8>(
        self,
        iomux: &Iomux,
    ) -> Pin<P, F, Input>
    where
        P: IomuxPin<PINCM> + Supports<F, PF>,
    {
        iomux.set::<P, F, PINCM, PF>(&self._pin);
        iomux.in_ena(PINCM);
        F::doe_clr();
        Pin {
            _pin: self._pin,
            _func: PhantomData,
            _mode: PhantomData,
        }
    }
}

#[allow(private_bounds)]
impl<P, F> Pin<P, F, Input>
where
    F: GpioSignal,
{
    pub fn is_high(&self) -> bool {
        F::din_is_high()
    }

    pub fn is_low(&self) -> bool {
        !self.is_high()
    }

    pub fn into_output<const PINCM: usize, const PF: u8>(
        self,
        iomux: &Iomux,
    ) -> Pin<P, F, Output>
    where
        P: IomuxPin<PINCM> + Supports<F, PF>,
    {
        iomux.set::<P, F, PINCM, PF>(&self._pin);
        F::doe_set();
        Pin {
            _pin: self._pin,
            _func: PhantomData,
            _mode: PhantomData,
        }
    }
}

impl<P, F> ErrorType for Pin<P, F, Output>
where
    F: GpioSignal,
{
    type Error = Infallible;
}

impl<P, F> ErrorType for Pin<P, F, Input>
where
    F: GpioSignal,
{
    type Error = Infallible;
}

impl<P, F> OutputPinHal for Pin<P, F, Output>
where
    F: GpioSignal,
{
    fn set_low(&mut self) -> Result<(), Self::Error> {
        Pin::set_low(self);
        Ok(())
    }

    fn set_high(&mut self) -> Result<(), Self::Error> {
        Pin::set_high(self);
        Ok(())
    }
}

impl<P, F> InputPinHal for Pin<P, F, Input>
where
    F: GpioSignal,
{
    fn is_high(&mut self) -> Result<bool, Self::Error> {
        Ok(Pin::is_high(self))
    }

    fn is_low(&mut self) -> Result<bool, Self::Error> {
        Ok(Pin::is_low(self))
    }
}
