# capsule_driver_sdhci: lifecycle and failures

This page covers what the driver keeps, its runtime lifecycle, its failure model, and what is implemented today.

## Privacy and persistence

The capsule reads and writes sector payloads only for explicit block wire
requests. It does not parse partitions, mount filesystems, cache disk
payloads, or persist host or card state. All broker grants are process
lifetime resources and are revoked by kernel teardown.

## Runtime lifecycle

Discovery lists every SDHCI function, Intel eMMC hosts first, then any other
host in device list order. Each is opened in turn: claim, memory decode on
with INTx off, slot BAR mapped, a generic host refused unless its slot type
is embedded, then the host reset (Software Reset For All read back clear,
Present State then idle, ADMA2 offered), so ADMA a dead driver left running
reaches nothing. Only then are the two DMA regions mapped and bus mastering
turned on, so a host refused before then never gets it; then the card is
brought from power on to transfer state, and sector 0 read once to prove
the data path. The first host whose card comes up is served for the life of
the capsule. Only when every host was refused for not being embedded is the
first removable slot served, card or no card. Before each request such a slot
reads its card detect and the removal the host latched: a card taken out is
dropped, a card put in is brought up once on a host reset for it (SD
first, then MMC, the host reset again between the two), and READ, WRITE
and FLUSH wait until GEOMETRY has described the card in the slot.

## Failure model

With no SDHCI function in the device list the capsule logs one line and
exits `EXIT_ABSENT` (2) before claiming anything. A host whose claim,
command write, mapping, reset, DMA or card bring-up fails is quiesced
(reset, power off), has bus mastering written off (a no-op until the broker
stores Command words as written, K6), and is released; a host still busy
after its reset is refused (`HostBusy`). When no host gives a card, the
whole walk is retried on the shared bounded schedule
(`nonos_libc::bring_up`), and running out logs the reason of the first host and
exits `EXIT_GAVE_UP` (6). Every host and card
wait is on the monotonic clock with its own deadline (`userland/capsule_driver_sdhci/src/emmc/sdhci`,
`userland/capsule_driver_sdhci/src/emmc/mmc`). A failed request answers -110 for a timeout, a status
carrying the host Error Interrupt Status or the card R1 error bit
(`userland/capsule_driver_sdhci/src/emmc/error/wire_codes.rs`), or -5; the kernel client reads every
status it does not name as an I/O error. A removable slot with no card, or
with one GEOMETRY has not described, answers -123; a card whose write
protect switch is on refuses WRITE with -30.

## Current implemented surface

- Intel eMMC hosts by id and generic embedded SDHCI slots; a removable slot
  on a machine with neither.
- SDHCI reset, power, clock, ADMA2 descriptors and the polled command engine.
- eMMC bring-up: OCR, CID, CSD, EXT_CSD, bus width and High Speed.
- SD memory card bring-up: CMD8, ACMD41 with HCS, the RCA of the card, CSD
  versions 1.0 and 2.0, four lines at Default Speed.
- The answers of a card held to what it may say: each bring-up command must
  find the card in the state the sequence put it in; an SD CSD version
  that disagrees with the card CCS, an RCA of 0, and a sector-mode eMMC
  CSD that does not defer to SEC_COUNT are refused, not followed.
- 512-byte block read, write and cache flush, up to 64 blocks a request.
- The block wire: health, geometry, read, write, flush, identify.
