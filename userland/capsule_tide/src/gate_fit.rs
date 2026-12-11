// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.
//! Fitted models measured (B7): for each pinned fit (the FITS of the tide_engine)
//! whose model the disk carries, the model is opened as the machine
//! class keeps it and timed alone (`gate_timed`), closed, then opened with
//! its fit and timed again. The `[TIDE-FIT]` line gives both decode rates,
//! the bytes each read a wave, and whether the two made the same tokens,
//! which a fit, being exact, must. "[TIDE-FIT] done" ends the pass.

use crate::gate_call::{body, call, open_tier};
use crate::gate_speed::rate;
use crate::gate_stock::timed;
use crate::gate_timed::Timed;
use crate::host::TideHost;
use crate::stats::note;
use alloc::format;
use tide_abi::{Handle, ModelInfo, Op, OpenModel, Priority, ALLOW_FITTED};
use tide_engine::fits::{Fit, FITS};
use tide_engine::service::Service;

const MIB: u64 = 1 << 20;

pub fn run(host: &mut TideHost, s: &mut Service) {
    if FITS.is_empty() {
        note(b"[TIDE-FIT] no fit is pinned\n");
    }
    for fit in FITS {
        if let Err((step, e)) = measure(host, s, fit) {
            note(format!("[TIDE-FIT] {}: failed at {step}: errno {e}\n", fit.tier).as_bytes());
        }
    }
    note(b"[TIDE-FIT] done\n");
}

fn measure(host: &mut TideHost, s: &mut Service, fit: &Fit) -> Result<(), (&'static str, i32)> {
    let (entry, full) = open_tier(host, s, fit.tier)?;
    let whole = timed(host, s, full.handle, Priority::Interactive, (0, 0));
    close(host, s, &full)?;
    let whole = whole?;
    let model_sha256 = entry.digest().ok_or(("catalogue", tide_abi::errno::EINVAL))?;
    let fitted_sha256 = fit.digest().ok_or(("fits", tide_abi::errno::EINVAL))?;
    let open =
        OpenModel { model_sha256, fitted_sha256, adapter_sha256: [0; 32], flags: ALLOW_FITTED };
    let info: ModelInfo = call(s, host, Op::OpenModel, &open, &[])
        .and_then(|b| body(&b))
        .map_err(|e| ("fitted", e))?;
    let fitted = timed(host, s, info.handle, Priority::Interactive, (0, 0));
    close(host, s, &info)?;
    let fitted = fitted?;
    let same = if whole.output == fitted.output { "the same" } else { "different" };
    note(
        format!(
            "[TIDE-FIT] {} fitted to {} MiB: full {} tokens/s, {} MiB read a wave; fitted {} tokens/s, {} MiB read a wave; {same} tokens\n",
            fit.tier,
            fit.budget_mib,
            rate(whole.decoded, whole.decode_ms),
            per_wave(&whole),
            rate(fitted.decoded, fitted.decode_ms),
            per_wave(&fitted),
        )
        .as_bytes(),
    );
    Ok(())
}

fn per_wave(t: &Timed) -> u64 {
    t.streamed.checked_div(t.waves).unwrap_or(0) / MIB
}

fn close(
    host: &mut TideHost,
    s: &mut Service,
    info: &ModelInfo,
) -> Result<(), (&'static str, i32)> {
    let h = Handle { id: info.handle as u64 };
    call(s, host, Op::CloseModel, &h, &[]).map(|_| ()).map_err(|e| ("close", e))
}
