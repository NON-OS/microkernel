//! Records the selected host, outgoing batch and supplied response.

use nonos_settle_proto::EPROTO;

#[derive(Default)]
pub struct Rpc {
    pub requests: Vec<(bool, Vec<u8>)>,
    pub reply: Vec<u8>,
}

impl Rpc {
    pub fn call(&mut self, _: u64, body: &[u8]) -> Result<Vec<u8>, i32> {
        self.requests.push((false, body.to_vec()));
        Ok(self.reply.clone())
    }

    pub fn call_second(&mut self, _: u64, body: &[u8]) -> Result<Vec<u8>, i32> {
        self.requests.push((true, body.to_vec()));
        if self.reply.is_empty() {
            Err(EPROTO)
        } else {
            Ok(self.reply.clone())
        }
    }
}
