# nonos_edid

The identification data a monitor hands over, parsed without allocation:
VESA E-EDID 1.4, its CTA-861 extension and DisplayID 1.3 and 2.0 sections carried
in extension blocks. `no_std`, no dependencies. The loader and every
display capsule read a panel through this crate, and `edid_proofs` runs
the same source on the host.

## API

- `Edid::parse(&[u8]) -> Result<Edid, Error>`: the header of the base block and
  checksum must hold (`Error::Short`, `Header`, `Checksum`). The extension
  count is byte 126, or the HDMI Forum EEODB when block 1 carries one,
  cut to the blocks actually handed over. Extensions are checked one by
  one as they are read; a bad one is skipped.
- Identity: `manufacturer`, `product`, `serial`, `serial_text`, `name`,
  `version`, `digital`.
- `native()`: the first detailed timing of the base block and the image size,
  exactly as the loader has read it. `size_mm()`, and `physical_mm()`
  packed `w | h << 16` for the CAPS of the display wire.
- `preferred()`: the first detailed timing of the base block, else a DisplayID
  type VII timing marked preferred, else the first one of a CTA extension.
- `for_each_timing(&mut dyn FnMut(Timing))`: every timing named anywhere,
  base block first: established I/II and III, standard (with 0xFA), CVT
  three byte codes, detailed timings, then per extension CTA detailed
  timings and VICs, or DisplayID types I-IV (1.3) and VII-IX (2.x; DMT IDs
  looked up in `nonos_modes/data/dmt.txt`). A `Timing` without `detail`
  names a picture and a rate only; `nonos_modes` computes its timing.
- `range_limits()`, including the 1.4 offset flags and the clock trim of CVT.
- `max_tmds_khz()`: the largest of the HDMI VSDB, HF-VSDB and HF-SCDB
  rates; 0 when none is given.
- `for_each_audio`, `basic_audio`: CTA short audio descriptors.
- `tile()`: DisplayID tiled display topology.
- `displayid_native()`: the native resolution and image size from DisplayID
  display parameters; `displayid_refresh()`: the refresh range from its range
  limits, past 255 Hz on 2.0. Layouts recalled from the VESA documents and
  marked unverified in the source.
- `vic(code) -> Option<Vic>`: the CTA-861 VIC table, built at compile time
  from `data/cta861_vics.txt`.

## Sources

Every layout is cited in the file that reads it: VESA E-EDID 1.4,
ANSI/CTA-861-H, HDMI 1.4b and 2.1 (the vendor blocks), VESA DisplayID 2.0
and 1.3. Where a bit placement was not checked against the document it is
marked unverified. `data/cta861_vics.txt` names its own source.
