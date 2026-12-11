//! The state of NOX for a swap, from the six answers `reads::calls` asks for it.
//! The rules are those of the final implementation: nothing can pause it, no
//! blacklist, and a fee sale that always runs at the threshold of the token and
//! chunk.

use nonos_nox_config::NOX_FINAL_IMPLEMENTATION;

use super::quote::NoxState;
use crate::error::NetError;
use crate::evm::network::Chain;
use crate::evm::reply::Answer;

pub(super) fn state(
    chain: &Chain,
    a: &[Answer],
) -> Result<Result<NoxState, &'static str>, NetError> {
    let data = |i: usize| a.get(i).ok_or(NetError::ReplyShape)?.data();
    let flag = |i: usize| -> Result<bool, NetError> { Ok(data(i)?.last() == Some(&1)) };
    let number = |i: usize| a.get(i).ok_or(NetError::ReplyShape)?.word();
    let slot = data(0)?;
    let implementation = slot.get(12..32).ok_or(NetError::ReplyShape)?;
    if implementation != NOX_FINAL_IMPLEMENTATION {
        return Ok(Err(
            "NOX's contract changed after this app was built. Update the app to swap NOX.",
        ));
    }
    let fees = data(1)?;
    let bps = |k: usize| -> Result<u16, NetError> {
        u16::try_from(super::parse::word(&fees, k)?).map_err(|_| NetError::ReplyShape)
    };
    Ok(Ok(NoxState {
        token: chain.nox_token,
        buy_bps: bps(0)?,
        sell_bps: bps(1)?,
        burn_share_bps: bps(3)?,
        exempt: flag(2)?,
        fee_sale: Some((number(3)?, number(4)?, number(5)?)),
    }))
}

#[cfg(test)]
#[path = "parse_nox_test.rs"]
mod parse_nox_test;
