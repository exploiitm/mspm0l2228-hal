use core::ptr;

use crate::pac;

pub enum CrcSize {
    Crc32,
    Crc16,
}

pub struct Crc {
    _crc: pac::Crcp0,
}

impl Crc {
    pub fn new(crc: pac::Crcp0, size: CrcSize) -> Self {
        Self::reset(&crc);
        Self::pwren(&crc);

        match size {
            CrcSize::Crc32 => {
                crc.crcp0_crcctrl().write(|w| w.polysize().crc32());
                crc.crcp0_crcpoly()
                    .write(|w| unsafe { w.bits(0x04C1_1DB7) });
            }
            CrcSize::Crc16 => {
                crc.crcp0_crcctrl().write(|w| w.polysize().crc16());
                crc.crcp0_crcpoly()
                    .write(|w| unsafe { w.bits(0x1021) });
            }
        }

        Self { _crc: crc }
    }

    pub fn seed(&self, seed: u32) {
        self._crc
            .crcp0_crcseed()
            .write(|w| unsafe { w.seed().bits(seed) });
    }

    pub fn set_bit_reverse(&self, reverse: bool) {
        self._crc.crcp0_crcctrl().modify(|_, w| {
            if reverse {
                w.bitreverse().reversed()
            } else {
                w.bitreverse().not_reversed()
            }
        });
    }

    /*
     * Byte stores, so INPUT_ENDIANNESS does not reorder the slice.
     * A 16-bit result comes back in the low half of result().
     * There is no output XOR; do that on the value you read.
     */
    pub fn update(&self, data: &[u8]) {
        let crcin = self._crc.crcp0_crcin().as_ptr() as *mut u8;

        for byte in data {
            unsafe {
                ptr::write_volatile(crcin, *byte);
            }
        }
    }

    pub fn result(&self) -> u32 {
        self._crc.crcp0_crcout().read().result().bits()
    }

    fn reset(crc: &pac::Crcp0) {
        crc.crcp0_gprcm(0).crcp0_rstctl().write(|w| {
            w.resetassert().assert();
            w.resetstkyclr().clr();
            w.key_unlock().unlock()
        });
    }

    fn pwren(crc: &pac::Crcp0) {
        crc.crcp0_gprcm(0).crcp0_pwren().write(|w| {
            w.enable().enable();
            w.key_unlock().unlock()
        });
    }
}
