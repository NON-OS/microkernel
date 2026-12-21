// NONOS Operating System (AGPL-3.0-or-later)

//! The TCP of net.tcp held to the RFCs it follows, one file per part: the
//! segment builder and option walk (RFC 9293, RFC 7323), the RTT estimator
//! (RFC 6298), the retransmit queue and its timer (RFC 9293, RFC 6298),
//! segment acceptability and the sequence comparisons, and the send window
//! and MSS (RFC 9293).

mod build;
mod options;
mod retx;
mod rtt;
mod seq;
mod window;
