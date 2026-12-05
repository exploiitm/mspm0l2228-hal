import pymupdf
import pandas as pd
from tqdm import tqdm
from pathlib import Path

cache_path = Path("im_table_cache.csv")

if cache_path.exists():
    print("[+] Cache found. Loading im_table_cache.csv")
    im_table = pd.read_csv(cache_path)
else:
    print("[!] Cache not found. Extracting tables from PDF...")

    doc = pymupdf.open("mspm0l2228.pdf")

    im_table = pd.concat(
        map(
            lambda e: e[0].to_pandas(),
            filter(
                lambda e: len(e) > 0,
                map(
                    lambda i: doc[i].find_tables().tables,
                    tqdm(
                        tuple(
                            filter(
                                lambda i: (
                                    "Pin Attributes (" in (x := doc[i].get_text())
                                    and "PINCM" in x
                                ),
                                range(len(doc)),
                            )
                        )
                    ),
                ),
            ),
        ),
        ignore_index=True,
    )

    im_table = (df := im_table.iloc[:, 7:])[
        ~df.iloc[:, 2].astype(str).str.contains(r"\(Non-IOMUX", regex=True)
    ].copy()

    im_table[["PIN NAME", "IOMUX REG", "IOMUX ADDR"]] = im_table[
        "PIN NAME/\nIOMUX REG/\nIOMUX ADDR"
    ].str.split("\n", expand=True)
    im_table = im_table.drop(
        columns=["PIN NAME/\nIOMUX REG/\nIOMUX ADDR", "IOMUX ADDR", "BUFFER\nTYPE"]
    )

    im_table[["PIN NAME", "IOMUX REG"]] = im_table[["PIN NAME", "IOMUX REG"]].ffill()

    im_table.columns = im_table.columns.str.replace("\n", " ", regex=False).str.strip()

    im_table.to_csv(cache_path, index=False)
    print(f"[+] Extracted and cached {len(im_table)} rows.")

print("[*] Loaded tables")

im_table["SIGNAL NAME"] = im_table["SIGNAL NAME"].str.replace(
    r"P([ABC])(\d+)", lambda m: f"Gpio{m.group(1)}{m.group(2)}", regex=True
)
im_table["SIGNAL NAME"] = im_table["SIGNAL NAME"].str.title()
im_table["SIGNAL"] = list(
    zip(
        im_table["SIGNAL NAME"].str.replace(
            r"_(\w)", lambda m: str(m.group(1).upper()), regex=True
        ),
        im_table["SIGNAL TYPE"],
    )
)
im_table["PIN"] = list(zip(im_table["PIN NAME"], im_table["IOMUX REG"]))
im_table = im_table.drop(
    columns=["PIN NAME", "IOMUX REG", "SIGNAL NAME", "SIGNAL TYPE"]
)
im_table = im_table.sort_values(by="SIGNAL")

with open("test_iomux.rs", "w") as f:
    f.write(
        """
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
pub enum PinMode { I, O, IO, A }
pub trait PinFunction {const INE: PinMode;}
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
        self.iomux.iomux_pincm(pincm).modify(|_, w| w.inena().enable());
    }

    pub fn in_dsa(&self, pincm: usize) {
        self.iomux.iomux_pincm(pincm).modify(|_, w| w.inena().disable());
    }

    pub fn set<P, F, const PINCM: usize, const PF: u8>(&self, _pin: P) -> &Self
    where
        F: PinFunction,
        P: Pin<PINCM> + Supports<F, PF>,
    {
        self.iomux.iomux_pincm(PINCM).write(|w| {
            unsafe { w.pf().bits(PF) };
            if F::INE == PinMode::I {self.in_ena(PINCM);}
            w.pc().connected()
        });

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

"""
        + "\n".join(
                f"pub struct {i}; impl PinFunction for {i} {{const INE: PinMode = PinMode::{st.replace("D", "")};}}"
            for i, st in sorted(set(im_table["SIGNAL"]))
        )
        + "\n\n"
        + "\n".join(
            f"pub struct {pin}; impl Pin<{int(pincm[5:]) - 1}> for {pin} {{}}"
            for pin, pincm in sorted(set(im_table["PIN"]), key = lambda x: int(x[1][5:]))
        )
        + "\n\n"
        + "\n".join(
            f"impl Supports<{signal[0]}, {pf}> for {pin[0]} {{}}"
            for _, pf, signal, pin in im_table.itertuples()
        )
    )

print("[*] Generated iomux code")
