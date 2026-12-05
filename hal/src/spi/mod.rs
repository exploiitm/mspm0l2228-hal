use crate::dma;
use crate::pac;
use crate::test_iomux::{
    Iomux, Pin, Spi1Cs0, Spi1Pico, Spi1Poci, Spi1Sck, Supports,
};
use paste::paste;

use crate::pin_periph_new;

pub struct SPI1 {
    _spi: pac::Spi1,
    _chan: dma::Channel<5>,
}

impl SPI1 {
    pin_periph_new!(Spi1, _spi, 5, sck, pico, poci, cs0);
    fn init(spi: &pac::Spi1) {
        spi.spi1_gprcm(0).spi1_rstctl().write(|w| {
            w.resetassert().assert();
            w.resetstkyclr().clr();
            w.key_unlock().unlock()
        });

        spi.spi1_gprcm(0).spi1_pwren().write(|w| {
            w.enable().enable();
            w.key_unlock().unlock()
        });

        // Configuration
        spi.spi1_ctl1().write(|w| w.enable().disable());
        spi.spi1_clksel().write(|w| w.sysclk_sel().enable());
        spi.spi1_clkdiv().write(|w| w.ratio().div_by_1());

        spi.spi1_ctl0().write(|w| {
            w.frf().motorola_4wire();
            w.dss().dss_8();
            w.cssel().cssel_1()
        });

        spi.spi1_ctl1().write(|w| {
            w.pes().disable();
            w.pren().disable();
            w.pten().disable();
            w.msb().enable();
            w.cp().enable()
        });
        spi.spi1_ctl1().modify(|_, w| w.enable().enable());

        spi.spi1_clkctl().modify(|_, w| unsafe { w.scr().bits(31) });

        spi.spi1_ctl1().modify(|_, w| w.cdmode().command());

        spi.spi1_ifls().write(|w| {
            w.rxiflsel().lvl_1_2();
            w.txiflsel().lvl_1_2()
        });
    }

    pub fn write_byte(&self, data: u8) {
        self._spi
            .spi1_txdata()
            .write(|w| unsafe { w.data().bits(data as u16) });
    }
}
