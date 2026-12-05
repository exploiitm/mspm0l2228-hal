import pandas as pd
from pathlib import Path

cache_path = Path("im_table_cache.csv")

if cache_path.exists():
    print("[+] Cache found. Loading im_table_cache.csv")
    im_table = pd.read_csv(cache_path)
else:
    print("[!] Cache not found. Extracting tables from PDF...")

    import pymupdf
    from tqdm import tqdm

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

out = Path("../src/iomux/iomux_traits.rs")
out.parent.mkdir(exist_ok=True)
with open(out, "w") as f:
    f.write(
        """use super::{Pin, PinFunction, PinMode, Supports};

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
