// NONOS Operating System (AGPL-3.0-or-later)
//! The network commands' pure parts: the direct gate, offline words, job waits.

// The commands that can only leave directly, and the rule that lets them:
// nonos_route_link's, the one every capsule holding Network goes by.
#[path = "../../capsule_terminal/src/command/builtin/direct_gate.rs"]
pub mod direct_gate;
#[path = "../../nonos_route_link/src/direct_only.rs"]
pub mod direct_only;
// What those commands say, before anything is sent, when the machine has
// no address: no cable and no Wi-Fi joined.
#[path = "../../capsule_terminal/src/command/builtin/offline_gate.rs"]
pub mod offline_gate;

// What a network job makes of the far end's silence each tick, and the one
// request a stepped `git clone` holds for its job to carry.
#[path = "../../capsule_terminal/src/mixnet/exchange/wait.rs"]
pub mod exchange_wait;
#[path = "../../capsule_terminal/src/git/transport/ask.rs"]
pub mod git_ask;
// When a git request is sent with a credential, and what the person is told.
#[path = "../../capsule_terminal/src/git/transport/with_credential.rs"]
pub mod with_credential;

// What nslookup says when a name gets no address.
#[cfg(test)]
#[path = "../../capsule_terminal/src/command/builtin/nox/nslookup_words.rs"]
pub mod nslookup_words;
// The line an http fetch leaves on the debug log as it ends.
#[cfg(test)]
#[path = "../../capsule_terminal/src/command/builtin/nox/http/log_line.rs"]
pub mod http_log_line;
// The line a lookup leaves on the debug log as it ends.
#[cfg(test)]
#[path = "../../capsule_terminal/src/command/builtin/nox/nslookup_log.rs"]
pub mod nslookup_log;
// What ping says when it cannot ping.
#[cfg(test)]
#[path = "../../capsule_terminal/src/command/builtin/ping/words.rs"]
pub mod ping_words;

#[cfg(test)]
mod direct_gate_tests;
#[cfg(test)]
mod http_log_line_tests;
#[cfg(test)]
mod network_job_tests;
#[cfg(test)]
mod nslookup_log_tests;
#[cfg(test)]
mod nslookup_words_tests;
#[cfg(test)]
mod offline_gate_tests;
#[cfg(test)]
mod ping_words_tests;
#[cfg(test)]
mod rail_v6_tests;
#[cfg(test)]
mod with_credential_tests;
