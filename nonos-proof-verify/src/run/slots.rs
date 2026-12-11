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

//! Check named trailers against the slots in an enrolment transcript.

use super::{outcome, Reader, Request};
use crate::check::check_v4;
use crate::report::{kind_name, Failure, Outcome, Report, Subject, Verdict};
use crate::slot::opens;
use crate::transcript;

pub(super) fn by_transcript(
    read: Reader,
    report: &mut Report,
    file: &str,
    given: Option<[u8; 32]>,
    req: &Request,
) {
    let text = match read(file)
        .and_then(|b| String::from_utf8(b).map_err(|_| format!("{file} is not text")))
    {
        Ok(t) => t,
        Err(e) => {
            report.refusal = Some((Verdict::CouldNotCheck, e));
            return;
        }
    };
    let tr = match transcript::read(&text) {
        Ok(tr) => tr,
        Err(e) => {
            report.refusal = Some((Verdict::Failed, format!("transcript {file}: {e}")));
            return;
        }
    };
    report.root = Some(given.unwrap_or(tr.root));
    if given.is_some_and(|g| g != tr.root) {
        report.refusal = Some((
            Verdict::Failed,
            format!("transcript {file} is for root {}, not the root given", crate::hex(&tr.root)),
        ));
        return;
    }
    report.transcript = Some((file.into(), tr.slots.len()));
    for t in &req.trailers {
        report.subjects.push(slotted(read, &tr, t, req.allow_dev));
    }
}

fn slotted(read: Reader, tr: &transcript::Transcript, t: &str, allow_dev: bool) -> Subject {
    match read(t) {
        Ok(bytes) => in_slot(tr, t, &bytes, allow_dev),
        Err(e) => Subject { outcome: Outcome::CouldNotCheck(e), ..Subject::new(t) },
    }
}

/// Check the trailer bytes in the transcript slot its path opens: the check
/// behind `transcript`, here and in the browser build.
pub fn in_slot(tr: &transcript::Transcript, label: &str, bytes: &[u8], allow_dev: bool) -> Subject {
    let mut s = Subject::new(label);
    let opened = if tr.native_only {
        nonos_attest_path::slot_of(bytes)
            .map(|index| crate::slot::Opens { kind: None, index: usize::from(index) })
    } else {
        opens(bytes)
    };
    let Some(o) = opened else {
        s.outcome = Outcome::Failed(crate::check::Refused::Malformed.into());
        return s;
    };
    s.slot = Some(o.index);
    s.kind = o.kind;
    let Some(slot) = tr.slots.get(o.index) else {
        s.outcome = Outcome::Failed(Failure {
            stage: "slot",
            code: 305,
            reason: format!("opens slot {}, which the transcript leaves as padding", o.index),
        });
        return s;
    };
    s.measurement = Some(*slot.measurement());
    s.caps = slot.caps();
    if o.kind.is_some_and(|k| k != slot.kind()) {
        s.outcome = Outcome::Failed(Failure {
            stage: "slot",
            code: 306,
            reason: format!(
                "a {} trailer for a {} slot",
                o.kind.map_or("development", kind_name),
                kind_name(slot.kind())
            ),
        });
        return s;
    }
    s.kind = Some(slot.kind());
    s.outcome = outcome(check_v4(&tr.root, slot.kind(), &slot.context(), bytes, allow_dev));
    s
}
