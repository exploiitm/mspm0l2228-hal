use crate::dma;
use crate::dma::{NoDma, UsesDma, WithDma, dma_config};
use crate::pac;
use core::marker::PhantomData;
mod cbc;
mod ecb;

pub trait AesMode {}
pub struct KeyLoad;
pub struct UnInit;
pub struct ModeECB;
pub struct ModeCBC;

impl AesMode for KeyLoad {}
impl AesMode for UnInit {}
impl AesMode for ModeECB {}
impl AesMode for ModeCBC {}

pub struct AesAdv<MODE: AesMode = KeyLoad, DMA: UsesDma = NoDma> {
    // Only handles 128-bit keys cry about it
    // I mean it prolly isn't too hard to add bigger
    // maybe later
    _aes: pac::Aesadv,
    _chan0: Option<dma::Channel<0>>,
    _chan1: Option<dma::Channel<1>>,
    _mode: PhantomData<MODE>,
    _dma_mode: PhantomData<DMA>,
}

impl<MODE: AesMode, DMA: UsesDma> AesAdv<MODE, DMA> {
    pub fn periph_reset(self) -> AesAdv<KeyLoad, DMA> {
        // Wipes KEYSTORE
        Self::reset(&self._aes);
        Self::pwren(&self._aes);
        AesAdv::<KeyLoad, DMA> {
            _aes: self._aes,
            _chan0: self._chan0,
            _chan1: self._chan1,
            _mode: PhantomData,
            _dma_mode: PhantomData,
        }
    }

    fn pwren(aes: &pac::Aesadv) {
        aes.aesadv_gprcm(0).aesadv_pwren().write(|w| {
            w.enable().enable();
            w.key_unlock().unlock()
        });
    }

    fn reset(aes: &pac::Aesadv) {
        aes.aesadv_gprcm(0).aesadv_rstctl().write(|w| {
            w.resetassert().assert();
            w.resetstkyclr().clr();
            w.key_unlock().unlock()
        });
    }
}

impl AesAdv<KeyLoad, NoDma> {
    pub fn new(aes: pac::Aesadv, key: [u32; 4]) -> AesAdv<UnInit> {
        Self::reset(&aes);
        Self::pwren(&aes);

        while aes.aesadv_ctrl().read().cntxt_rdy().is_notready() {}
        while aes.aesadv_ctrl().read().input_rdy().is_empty() {}

        aes.aesadv_key0().write(|w| unsafe { w.bits(key[0]) });
        aes.aesadv_key1().write(|w| unsafe { w.bits(key[1]) });
        aes.aesadv_key2().write(|w| unsafe { w.bits(key[2]) });
        aes.aesadv_key3().write(|w| unsafe { w.bits(key[3]) });

        AesAdv::<UnInit> {
            _aes: aes,
            _chan0: None,
            _chan1: None,
            _mode: PhantomData,
            _dma_mode: PhantomData,
        }
    }
}
impl<DMA: UsesDma> AesAdv<KeyLoad, DMA> {
    pub fn keyload(self, key: [u32; 4]) -> AesAdv<UnInit, DMA> {
        let aes = self._aes;
        Self::reset(&aes);
        Self::pwren(&aes);

        while aes.aesadv_ctrl().read().cntxt_rdy().is_notready() {}
        while aes.aesadv_ctrl().read().input_rdy().is_empty() {}
        aes.aesadv_key0().write(|w| unsafe { w.bits(key[0]) });
        aes.aesadv_key1().write(|w| unsafe { w.bits(key[1]) });
        aes.aesadv_key2().write(|w| unsafe { w.bits(key[2]) });
        aes.aesadv_key3().write(|w| unsafe { w.bits(key[3]) });

        AesAdv::<UnInit, DMA> {
            _aes: aes,
            _chan0: self._chan0,
            _chan1: self._chan1,
            _mode: PhantomData,
            _dma_mode: PhantomData,
        }
    }
}

impl<DMA: UsesDma> AesAdv<UnInit, DMA> {
    pub fn to_ecb(self) -> AesAdv<ModeECB, DMA> {
        self._aes.aesadv_ctrl().write(|w| {
            w.save_cntxt().no_effect();
            w.keysize().k128();
            w.dir().encrypt()
        });

        AesAdv::<ModeECB, DMA> {
            _aes: self._aes,
            _chan0: self._chan0,
            _chan1: self._chan1,
            _mode: PhantomData,
            _dma_mode: PhantomData,
        }
    }

    pub fn to_cbc(self) -> AesAdv<ModeCBC, DMA> {
        self._aes.aesadv_ctrl().write(|w| {
            w.save_cntxt().no_effect();
            w.cbc().enable();
            w.keysize().k128();
            w.dir().encrypt()
        });

        AesAdv::<ModeCBC, DMA> {
            _aes: self._aes,
            _chan0: self._chan0,
            _chan1: self._chan1,
            _mode: PhantomData,
            _dma_mode: PhantomData,
        }
    }
}

impl<MODE: AesMode> AesAdv<MODE, NoDma> {
    pub fn use_dma(
        self,
        chan0: dma::Channel<0>,
        chan1: dma::Channel<1>,
    ) -> AesAdv<MODE, WithDma> {
        AesAdv::<MODE, WithDma> {
            _aes: self._aes,
            _chan0: Some(chan0),
            _chan1: Some(chan1),
            _mode: PhantomData,
            _dma_mode: PhantomData,
        }
    }
}

impl<MODE: AesMode> AesAdv<MODE, WithDma> {
    pub fn dma_preconfig(
        &self,
        dma: &dma::Dma,
        chan0: &dma::Channel<0>,
        chan1: &dma::Channel<1>,
    ) {
        self._aes
            .aesadv_dma_hs()
            .write(|w| w.dma_data_ack().dma_disable());
        self._aes
            .aesadv_int_event1(0)
            .aesadv_int_event1_imask()
            .write(|w| w.trig0().clr());
        self._aes
            .aesadv_int_event2(0)
            .aesadv_int_event2_imask()
            .write(|w| w.trig1().clr());
        dma.disable(chan0);
        dma.disable(chan1);

        dma.dma_init(
            chan0,
            &dma_config::DmaConfig {
                src_increment: dma_config::Increment::Increment,
                dst_increment: dma_config::Increment::Unchanged,
                src_width: dma_config::Width::Word,
                dst_width: dma_config::Width::Word,
                trigger_map: dma_config::DmaTrigger::Aes0,
                transfer_mode: dma_config::TransferMode::Single
            },
        );

        dma.dma_init(
            chan1,
            &dma_config::DmaConfig {
                src_increment: dma_config::Increment::Unchanged,
                dst_increment: dma_config::Increment::Increment,
                src_width: dma_config::Width::Word,
                dst_width: dma_config::Width::Word,
                trigger_map: dma_config::DmaTrigger::Aes1,
                transfer_mode: dma_config::TransferMode::Single
            },
        );
    }

    pub fn dma_postconfig(&self, dma: &dma::Dma, chan1: &dma::Channel<1>) {
        self._aes
            .aesadv_dma_hs()
            .write(|w| w.dma_data_ack().dma_enable());

        self._aes
            .aesadv_int_event1(0)
            .aesadv_int_event1_imask()
            .write(|w| w.trig0().set_());

        self._aes
            .aesadv_int_event2(0)
            .aesadv_int_event2_imask()
            .write(|w| w.trig1().set_());

        dma.dma_wait(chan1);
    }
}

#[derive(Debug)]
pub enum AesFunctionError {
    BufferMismatchError(usize, usize),
    BlockSizeError(usize),
}
