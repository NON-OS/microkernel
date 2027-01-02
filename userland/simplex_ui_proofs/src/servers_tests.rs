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

//! A person's own SMP server: `/server <address>` is checked for its shape,
//! tested by the core, and set only once it passed; each step is said in
//! the header, and what the core says of a failed test is held as every
//! string from outside is.

use crate::fixture::{event, ready, recorded};
use crate::model::focus::Focus;
use crate::model::servers::{smp_host, Server, NOT_A_SERVER, ONION_ONLY_TOR, SERVER_MAX};
use crate::proto::cmd::Cmd;
use crate::proto::envelope::Incoming;

const SRV: &str = "smp://u2dS9sG8nMNURyZwqASV4yROM28Er0luVTx5X1CsMrU=@smp.example.org:5223";

fn typed(line: &str) -> crate::model::state::Model {
    let mut m = ready();
    m.outbox.clear();
    (m.focus, m.compose) = (Focus::Compose, String::from(line));
    assert!(m.submit() || m.outbox.is_empty());
    m
}

#[test]
fn a_server_of_the_right_shape_reads_its_host() {
    assert_eq!(smp_host(SRV), Some("smp.example.org"));
    assert_eq!(smp_host("smp://k@a.onion,b.example"), Some("a.onion,b.example"));
    assert_eq!(smp_host("smp://k_-=@h"), Some("h"));
}

#[test]
fn anything_else_is_not_a_server() {
    let long = format!("smp://k@{}", "h".repeat(SERVER_MAX));
    for bad in [
        "",
        "smp://",
        "smp://@host",
        "smp://key@",
        "https://key@host",
        "xftp://key@host",
        "smp://ke y@host",
        "smp://key@ho st",
        "smp://key@host/path",
        "smp://key@host:0",
        "smp://key@host:65536",
        "smp://key@host:",
        "smp://key@.host",
        "smp://key@host,",
        "smp://key@host\u{1b}[2J",
        "smp://key@hóst",
        long.as_str(),
    ] {
        assert_eq!(smp_host(bad), None, "{bad:?}");
    }
}

#[test]
fn a_typed_server_is_tested_and_set_only_once_it_passed() {
    let mut m = typed(&format!("/server {SRV}"));
    assert_eq!(m.outbox, [Cmd::TestServer(SRV.into())]);
    assert_eq!(m.outbox[0].text(), format!("/smp test {SRV}"));
    assert_eq!(m.notice, "testing the server at smp.example.org");
    assert!(m.compose.is_empty());
    m.outbox.clear();
    assert!(m.apply(event(r#"{"type":"serverTestResult","testFailure":null}"#)));
    assert_eq!(m.outbox, [Cmd::SetServer(SRV.into())]);
    assert_eq!(m.outbox[0].text(), format!("/smp {SRV}"));
    assert_eq!(m.server, Some(Server::Setting(SRV.into())));
    m.outbox.clear();
    m.apply(event(r#"{"type":"serverTestResult","testFailure":null}"#));
    assert!(m.outbox.is_empty(), "a second result is not a second set");
    assert_eq!(m.server, Some(Server::Setting(SRV.into())));
    assert!(m.apply(event(r#"{"type":"cmdOk"}"#)));
    assert_eq!(m.notice, "new chats use your server at smp.example.org");
    assert!(m.server.is_none() && m.outbox.is_empty());
}

#[test]
fn a_server_whose_answer_went_with_the_channel_is_tested_once_more() {
    let passed = r#"{"type":"serverTestResult","testFailure":null}"#;
    for setting in [false, true] {
        let mut m = typed(&format!("/server {SRV}"));
        if setting {
            m.apply(event(passed));
        }
        m.lost();
        let again = [Cmd::Network, Cmd::FilesFolder, Cmd::Chats, Cmd::TestServer(SRV.into())];
        assert_eq!(m.outbox, again, "once, and not set before it passed");
        m.outbox.clear();
        m.apply(Incoming { corr: None, resp: recorded("/_get chats 1 pcc=on") });
        assert_eq!(m.notice, "testing the server at smp.example.org");
        m.apply(event(passed));
        assert_eq!(m.outbox, [Cmd::SetServer(SRV.into())]);
        m.outbox.clear();
        m.apply(event(r#"{"type":"cmdOk"}"#));
        assert!(m.server.is_none());
        m.lost();
        assert_eq!(m.outbox, [Cmd::Network, Cmd::FilesFolder, Cmd::Chats], "a server set is done");
    }
}

#[test]
fn a_failed_test_sets_nothing_and_says_why_held() {
    let mut m = typed(&format!("/server {SRV}"));
    m.outbox.clear();
    let failed = r#"{"type":"serverTestResult","testFailure":{"testStep":"TSConnect\u001b[2J\u202e","testError":{"type":"BROKER","brokerErr":{"type":"NETWORK"}}}}"#;
    m.apply(event(failed));
    assert!(m.outbox.is_empty(), "a server that failed is never set");
    assert!(m.server.is_none());
    assert!(m
        .notice
        .starts_with("the server at smp.example.org did not answer the test (TSConnect"));
    assert!(m.notice.ends_with("check its address, or keep the servers you had"), "{}", m.notice);
    assert!(!m.notice.chars().any(|c| c.is_control() || c == '\u{202e}'), "{:?}", m.notice);
}

#[test]
fn a_refusal_while_setting_is_said_and_a_result_not_asked_for_is_not_used() {
    let mut m = typed(&format!("/server {SRV}"));
    m.apply(event(r#"{"type":"serverTestResult","testFailure":null}"#));
    m.apply(event(r#"{"type":"chatCmdError","chatError":{"type":"error","errorType":{"type":"invalidServer"}}}"#));
    assert_eq!(
        m.notice,
        "the server at smp.example.org was not set (error invalidServer): check its address and type /server again"
    );
    assert!(m.server.is_none());
    let mut idle = ready();
    idle.outbox.clear();
    idle.apply(event(r#"{"type":"serverTestResult","testFailure":null}"#));
    assert!(idle.outbox.is_empty(), "no test was asked, nothing is set");
}

#[test]
fn a_line_that_is_not_a_server_is_refused_with_words() {
    let m = typed("/server smp.example.org");
    assert!(m.outbox.is_empty());
    assert_eq!(m.notice, NOT_A_SERVER);
    assert!(m.server.is_none());
}

/// A server on a Tor onion service that failed its test says that only Tor
/// reaches it and what to do on Nym; a server on a public name does not.
#[test]
fn a_failed_onion_server_says_only_tor_reaches_it() {
    let onion = "smp://u2dS9sG8nMNURyZwqASV4yROM28Er0luVTx5X1CsMrU=@abcdefghijklmnopqrstuvwxyz234567abcdefghijklmnopqrstuvwx.onion:5223";
    let failed = r#"{"type":"serverTestResult","testFailure":{"testStep":"TSConnect","testError":{"type":"BROKER","brokerErr":{"type":"HOST"}}}}"#;
    let mut m = typed(&format!("/server {onion}"));
    m.apply(event(failed));
    assert!(m.notice.ends_with(ONION_ONLY_TOR), "{}", m.notice);
    assert!(
        ONION_ONLY_TOR.contains("choose Tor") && ONION_ONLY_TOR.ends_with("type /server again")
    );
    let mut m = typed(&format!("/server {SRV}"));
    m.apply(event(failed));
    assert!(!m.notice.contains("Tor"), "{}", m.notice);
}
