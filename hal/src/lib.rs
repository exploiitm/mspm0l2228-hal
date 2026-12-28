#![no_std]

pub mod aes;
pub mod crc;
pub mod dma;
pub mod flash;
pub mod gpio;
pub mod i2c;
pub mod iomux;
pub mod mpu;
pub mod spi;
pub mod trng;
pub mod uart;
mod utils;

pub use mspm0l2228_pac as pac;
