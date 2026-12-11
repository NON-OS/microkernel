// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel signature of the stage check over images laid out as sign-kernel
//! lays them out, with throwaway keys: a well signed image admitted with
//! its hash, rollback index and proof; and refused, each for its own
//! reason, when any byte the signatures cover changes, when either
//! signature or signer id changes, when the fields of the footer or
//! algorithms are not those of the loader, and when the trusted keys are others.
//! The header of the carried kernel is held to what iBoot loaded.

use crate::carry::{self, Carried, CarryError};
use crate::image_format::ImageValidationError;
use crate::kernel_check::{mldsa65_id, signed, Anchors, Refused, BUNDLE_MAGIC};
use ed25519_dalek::{Signer, SigningKey};

mod shared_keys;
use shared_keys::*;
mod shared_images;
use shared_images::*;

mod admitted;
mod attested;
mod carried;
mod untrusted;
