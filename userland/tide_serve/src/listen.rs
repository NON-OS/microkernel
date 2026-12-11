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
//! The reading thread of the server.

use crate::serve::Job;
use crate::{chat, http};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::Sender;

/// The reading thread: the request of each connection read and parsed; health
/// and refusals answered here, chat requests handed to the engine.
pub fn read_requests(listener: TcpListener, jobs: Sender<Job<TcpStream>>) {
    for stream in listener.incoming() {
        let stream = match stream {
            Ok(s) => s,
            Err(e) => {
                eprintln!("tide-serve: a connection failed before its request: {e}");
                continue;
            }
        };
        let (status, body) = match http::read(&stream) {
            Err(why) => (400, chat::error(&why)),
            Ok(r) => match (r.method.as_str(), r.path.as_str()) {
                ("GET", "/health") => (200, br#"{"status":"ok"}"#.to_vec()),
                ("POST", "/v1/chat/completions") => match chat::parse(&r.body) {
                    Err(why) => (400, chat::error(&why)),
                    Ok(ask) => match jobs.send(Job { ask, out: stream }) {
                        Ok(()) => continue,
                        Err(_) => return,
                    },
                },
                _ => (404, chat::error("no such endpoint")),
            },
        };
        if let Err(e) = http::write(&stream, status, &body) {
            eprintln!("tide-serve: an answer could not be sent: {e}");
        }
    }
}
