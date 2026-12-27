mod decode;
mod encode;
mod errno;
mod header;
mod limits;
mod ops;
mod wipe;

pub use decode::{parse, refused};
pub use encode::response;
pub use errno::{E_BAD_OP, E_BUSY, E_INVAL, E_NACK, E_OK, E_TIMEOUT};
pub use header::{Request, HDR_LEN};
pub use limits::{IPC_PAYLOAD_MAX, TRANSFER_READ_MAX, TRANSFER_WRITE_MAX};
pub use ops::{
    OP_ACPI_HID, OP_CONTROLLER_INFO, OP_GPIO_DOORBELL, OP_HEALTHCHECK, OP_PROBE, OP_REFUSE_HID,
    OP_REGISTER_SNAPSHOT, OP_TIMING_INFO, OP_TRANSFER,
};
pub use wipe::wipe;
