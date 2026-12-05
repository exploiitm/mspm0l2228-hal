/*
*   Tests GPIO and Trng
*   Randomly tries lighting all 3 LEDS
* */

#![no_std]
#![no_main]

// pick a panicking behavior
use panic_halt as _; // you can put a breakpoint on `rust_begin_unwind` to catch panics
// use panic_abort as _; // requires nightly
// use panic_itm as _; // logs messages over ITM; requires ITM support
// use panic_semihosting as _; // logs messages to the host stderr; requires a debugger

use cortex_m_rt::entry;

use core::arch::asm;
use mspm0l2228_hal::{
    dma, gpio, pac,
    iomux::{self, Gpioa16, GpioaPinBundle, Gpiob9, Gpiob10, GpiobPinBundle},
    trng,
    uart::UartWrite,
};

#[inline(always)]
fn delay(millis: u32) {
    // 75449 -> .98126864
    for _ in 0..(millis * 76889 / 1000) {
        unsafe { asm!("nop") };
    }
}

#[entry]
fn main() -> ! {
    let p = pac::Peripherals::take().unwrap();

    gpio::init(p.gpioa, p.gpiob, p.gpioc);
    let dma = dma::Dma::new(p.dma);
    let chans = dma.chans();

    let iomux = iomux::Iomux::new(p.iomux);
    let bundle_a = GpioaPinBundle::new();
    let bundle_b = GpiobPinBundle::new();
    let blue_led = gpio::Pin::new(bundle_a.pa16).into_output(&iomux, Gpioa16);
    let red_led = gpio::Pin::new(bundle_b.pb10).into_output(&iomux, Gpiob10);
    let green_led = gpio::Pin::new(bundle_b.pb9).into_output(&iomux, Gpiob9);

    blue_led.set_high();
    let trng = mspm0l2228_hal::trng::Trng::new(p.trng, trng::ClockDiv::Div2);
    blue_led.set_low();

    let uart = mspm0l2228_hal::uart::Uart0::new(
        p.uart0,
        &iomux,
        chans.chan2,
        115200,
        bundle_a.pa11,
        bundle_a.pa10,
    );

    match trng {
        Ok(trng) => loop {
            let x = trng.trng_gen_u32();
            match x % 3 {
                0 => blue_led.set_high(),
                1 => red_led.set_high(),
                2 => green_led.set_high(),
                _ => (),
            };
            let x = trng.trng_gen_u32();
            match x % 3 {
                0 => blue_led.set_low(),
                1 => red_led.set_low(),
                2 => green_led.set_low(),
                _ => (),
            };

            delay(100);
            uart.write_byte('a' as u8);
        },
        Err(trng::TrngInitError::AnalogBlockHealthCheck) => loop {
            red_led.set_high();
            delay(100);
            red_led.set_low();
            delay(100);
        },
        Err(trng::TrngInitError::DigitalBlockHealthCheck(_err)) => loop {
            green_led.set_high();
            delay(100);
            green_led.set_low();
            delay(100);
        },
    }
}
