//! net.core parse_req.rs and TCP recv_cap.rs, mounted by path for the framing tests.

#[path = "../../../src/server/parse_req.rs"]
pub mod parse_req;

#[path = "../../../src/server/handlers/tcp/recv_cap.rs"]
pub mod recv_cap;
