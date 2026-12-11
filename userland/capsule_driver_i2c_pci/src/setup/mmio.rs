use nonos_libc::{mk_device_release, slice::into::mmio_map_into, MmioMapOut};

use crate::constants::{BAR_INDEX, BAR_OFFSET, PAGE_MASK};
use crate::discover::Found;

pub fn map(dev: Found, claim_epoch: u64) -> Result<MmioMapOut, &'static str> {
    let mut out = MmioMapOut { user_va: 0, length: 0, grant_id: 0 };
    let length = (dev.bar0_size + PAGE_MASK) & !PAGE_MASK;
    let r = mmio_map_into(dev.device_id, claim_epoch, BAR_INDEX, 0, BAR_OFFSET, length, &mut out);
    if r < 0 {
        let _ = mk_device_release(dev.device_id);
        Err("i2c-pci: mmio map failed")
    } else {
        Ok(out)
    }
}
