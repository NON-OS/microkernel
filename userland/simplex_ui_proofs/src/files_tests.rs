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

//! Files and pictures. The box's name rule is held before any call; `/file`
//! sends a file of the files folder, `/save` takes the newest offered one
//! under a name the box takes; what the core says as a file moves replaces
//! the item; a picture's preview is kept only small and of a known kind,
//! before anything decodes it; and names from the other side are held as
//! every string from outside is.

use crate::fixture::event;
use crate::history_tests::{here, info, item, open, opened, page};
use crate::model::box_file::{box_name, safe_name, NAME_MAX};
use crate::model::files::{file_line, NOT_A_NAME, NO_OFFER};
use crate::model::focus::Focus;
use crate::model::state::Model;
use crate::proto::cmd::Cmd;
use crate::proto::file::{FileInfo, FileState, Why};
use crate::proto::picture::{Picture, PREVIEW_MAX, TOO_LARGE, UNREADABLE};

fn with_file(id: i64, name: &str, status: &str) -> String {
    item(id, "").replace(
        r#""content":"#,
        &format!(r#""file":{{"fileId":{id},"fileName":"{name}","fileSize":12,"fileStatus":{{"type":"{status}"}}}},"content":"#),
    )
}

fn line(m: &mut Model, text: &str) {
    m.outbox.clear();
    (m.focus, m.compose) = (Focus::Compose, String::from(text));
    m.submit();
}

#[test]
fn the_box_takes_a_name_by_its_rule() {
    for good in ["a", "photo 1.jpg", "отчёт.pdf", &"x".repeat(NAME_MAX)] {
        assert!(box_name(good), "{good:?}");
    }
    for bad in [
        "",
        ".hidden",
        "a/b",
        "../x",
        "a..b",
        "a\u{0}",
        "a\nb",
        "a\u{7f}",
        &"x".repeat(NAME_MAX + 1),
    ] {
        assert!(!box_name(bad), "{bad:?}");
    }
    assert_eq!(safe_name("../../etc/passwd").as_deref(), Some("_._.__etc_passwd"));
    assert_eq!(safe_name(".bashrc").as_deref(), Some("_bashrc"));
    assert_eq!(safe_name("a\u{1b}[2Jb").as_deref(), Some("a_[2Jb"));
    let long = safe_name(&"é".repeat(NAME_MAX)).unwrap();
    assert!(long.len() <= NAME_MAX && box_name(&long));
    assert_eq!(safe_name(""), None);
}

#[test]
fn the_core_is_told_the_files_folder_first() {
    let m = Model::new();
    assert_eq!(m.outbox[1], Cmd::FilesFolder);
    assert_eq!(m.outbox[1].text(), "/_files_folder /root/files");
}

#[test]
fn a_file_of_the_folder_is_sent_by_a_name_the_box_takes() {
    let mut m = opened(1, 3);
    line(&mut m, "/file report \"v2\".pdf");
    assert_eq!(m.outbox, [Cmd::SendFile(here(), "report \"v2\".pdf".into())]);
    assert_eq!(
        m.outbox[0].text(),
        r#"/_send @7 json [{"fileSource":{"filePath":"/root/files/report \"v2\".pdf"},"msgContent":{"type":"file","text":""}}]"#
    );
    line(&mut m, "/file ../secret");
    assert!(m.outbox.is_empty());
    assert_eq!(m.notice, NOT_A_NAME);
}

#[test]
fn save_takes_the_newest_offer_under_a_safe_name_and_says_when_it_is_whole() {
    let mut m = opened(1, 3);
    line(&mut m, "/save");
    assert!(m.outbox.is_empty());
    assert_eq!(m.notice, NO_OFFER);
    page(
        &mut m,
        &[
            with_file(10, "old.txt", "rcvInvitation"),
            with_file(11, "../evil\u{202e}.sh", "rcvInvitation"),
        ],
    );
    let f = open(&m).items.iter().find(|i| i.id == 11).unwrap().file.clone().unwrap();
    assert_eq!((f.id, f.state), (11, FileState::Offered));
    assert_eq!(f.name, "../evil.sh", "the name is held as every name is");
    assert_eq!(file_line(&f), "file ../evil.sh (12 bytes), offered; /save takes it");
    line(&mut m, "/save");
    assert_eq!(m.outbox, [Cmd::ReceiveFile(11, "_._evil.sh".into())]);
    assert_eq!(m.outbox[0].text(), "/freceive 11 /root/files/_._evil.sh");
    let done = with_file(11, "evil.sh", "rcvComplete");
    m.apply(event(&format!(
        r#"{{"type":"rcvFileComplete","chatItem":{{"chatInfo":{},"chatItem":{done}}}}}"#,
        info()
    )));
    let f = open(&m).items.iter().find(|i| i.id == 11).unwrap().file.clone().unwrap();
    assert_eq!(f.state, FileState::Received);
    assert_eq!(m.notice, "“evil.sh” is in the files folder");
    line(&mut m, "/save");
    assert_eq!(
        m.outbox,
        [Cmd::ReceiveFile(10, "old.txt".into())],
        "a received file is not offered"
    );
    let failed = with_file(10, "old.txt", "rcvError");
    m.apply(event(&format!(
        r#"{{"type":"rcvFileError","chatItem_":{{"chatInfo":{},"chatItem":{failed}}}}}"#,
        info()
    )));
    let f = open(&m).items.iter().find(|i| i.id == 10).unwrap().file.clone().unwrap();
    assert_eq!(f.state, FileState::NotReceived(Why::Other));
}

fn with_status(id: i64, status: &str) -> String {
    with_file(id, "big.zip", "x").replace(r#"{"type":"x"}"#, status)
}

fn moved(m: &mut Model, kind: &str, it: &str) -> FileState {
    m.apply(event(&format!(
        r#"{{"type":"{kind}","chatItem_":{{"chatInfo":{},"chatItem":{it}}}}}"#,
        info()
    )));
    open(m).items.iter().find(|i| i.id == 30).unwrap().file.clone().unwrap().state
}

#[test]
fn a_file_server_out_of_reach_or_a_file_gone_from_it_is_said_in_words() {
    let mut m = opened(1, 3);
    page(&mut m, &[with_file(30, "big.zip", "rcvInvitation")]);
    let host =
        r#"{"type":"rcvWarning","rcvFileError":{"type":"relay","srvError":{"type":"host"}}}"#;
    let net = r#"{"type":"rcvWarning","rcvFileError":{"type":"relay","srvError":{"type":"other","srvError":"NETWORK"}}}"#;
    let late = r#"{"type":"sndWarning","sndFileError":{"type":"relay","srvError":{"type":"other","srvError":"TIMEOUT"}}}"#;
    for (kind, status) in
        [("rcvFileWarning", host), ("rcvFileWarning", net), ("sndFileWarning", late)]
    {
        assert_eq!(
            moved(&mut m, kind, &with_status(30, status)),
            FileState::Waiting(Why::Unreachable),
            "{status}"
        );
        assert_eq!(
            m.notice,
            "“big.zip”: waiting: the file server cannot be reached; SimpleX keeps trying"
        );
    }
    let expired = r#"{"type":"rcvError","rcvFileError":{"type":"auth"}}"#;
    assert_eq!(
        moved(&mut m, "rcvFileError", &with_status(30, expired)),
        FileState::NotReceived(Why::Expired)
    );
    assert_eq!(
        m.notice,
        "“big.zip”: not received: the file server no longer has it; it expired or the sender took it back"
    );
    line(&mut m, "/save");
    assert_eq!(m.notice, NO_OFFER, "a file gone from the server is not offered");
    for (status, state) in [
        (
            r#"{"type":"rcvError","rcvFileError":{"type":"other","fileError":"XFTP \"s\" NO_FILE"}}"#,
            FileState::NotReceived(Why::Expired),
        ),
        (
            r#"{"type":"rcvError","rcvFileError":{"type":"noFile"}}"#,
            FileState::NotReceived(Why::Missing),
        ),
        (
            r#"{"type":"rcvError","rcvFileError":{"type":"blocked","server":"s","blockInfo":{}}}"#,
            FileState::NotReceived(Why::Blocked),
        ),
        (
            r#"{"type":"rcvError","rcvFileError":{"type":"relay","srvError":{"type":"version"}}}"#,
            FileState::NotReceived(Why::OldServer),
        ),
        (
            r#"{"type":"sndError","sndFileError":{"type":"relay","srvError":{"type":"other","srvError":"QUOTA"}}}"#,
            FileState::NotSent(Why::Other),
        ),
        (r#"{"type":"sndError","sndFileError":{"type":"auth"}}"#, FileState::NotSent(Why::Expired)),
        (r#"{"type":"rcvCancelled"}"#, FileState::Stopped),
    ] {
        assert_eq!(moved(&mut m, "sndFileError", &with_status(30, status)), state, "{status}");
    }
    let f = open(&m).items.iter().find(|i| i.id == 30).unwrap().file.clone().unwrap();
    assert_eq!(file_line(&f), "file big.zip (12 bytes), stopped");
    let big = FileInfo { size: 48_000_000, ..f.clone() };
    assert_eq!(file_line(&big), "file big.zip (45 MiB), stopped", "a size reads at a glance");
    let odd = FileInfo { size: -5, ..f.clone() };
    assert_eq!(file_line(&odd), "file big.zip (0 bytes), stopped", "a size below 0 is none");
    moved(
        &mut m,
        "sndFileError",
        &with_status(30, r#"{"type":"sndError","sndFileError":{"type":"auth"}}"#),
    );
    assert_eq!(m.notice, "“big.zip”: not sent: the file server refused it");
    let far = format!("{}NETWORK", "x".repeat(300));
    let status =
        format!(r#"{{"type":"rcvError","rcvFileError":{{"type":"other","fileError":"{far}"}}}}"#);
    assert_eq!(
        moved(&mut m, "rcvFileError", &with_status(30, &status)),
        FileState::NotReceived(Why::Other),
        "only the start of the core's own words is read"
    );
    assert_eq!(m.notice, "“big.zip”: not received: SimpleX could not move it");
    let shown =
        file_line(&open(&m).items.iter().find(|i| i.id == 30).unwrap().file.clone().unwrap());
    assert_eq!(shown, "file big.zip (12 bytes), not received: SimpleX could not move it");
    assert!(!shown.contains('x'), "the core's own words are not shown");
}

fn picture(uri: &str) -> String {
    item(20, "").replace(
        r#"{"type":"text","text":""}"#,
        &format!(r#"{{"type":"image","text":"","image":"{uri}"}}"#),
    )
}

#[test]
fn a_picture_item_carries_its_decoded_preview_or_why_not() {
    let png = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAQAAAADCAIAAAA7ljmRAAAAHElEQVR4nE3GoQEAAAgDIOb/P8+oJEIrQOrMuwVgQwMDjJ13DQAAAABJRU5ErkJggg==";
    let mut m = opened(1, 3);
    page(&mut m, &[picture(png)]);
    let shown = open(&m).items.iter().find(|i| i.id == 20).unwrap().preview.clone();
    assert!(matches!(shown, Some(Picture::Shown { w: 4, h: 3, .. })), "{shown:?}");
    let big = format!("data:image/jpg;base64,{}", "A".repeat(PREVIEW_MAX));
    for (uri, why) in [
        (big.as_str(), TOO_LARGE),
        ("data:image/svg+xml;base64,PHN2Zz4=", UNREADABLE),
        ("https://x/y.png", UNREADABLE),
    ] {
        let mut m = opened(1, 3);
        page(&mut m, &[picture(uri)]);
        let it = open(&m).items.iter().find(|i| i.id == 20).cloned().unwrap();
        assert_eq!(it.preview, Some(Picture::Refused(why)), "{}", &uri[..uri.len().min(40)]);
    }
    let plain = open(&m).items.iter().find(|i| i.id == 3).unwrap().preview.clone();
    assert_eq!(plain, None, "a text message has no picture");
}

#[test]
fn the_list_says_a_file_or_a_picture_a_last_message_carries() {
    let png = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAQAAAADCAIAAAA7ljmRAAAAHElEQVR4nE3GoQEAAAgDIOb/P8+oJEIrQOrMuwVgQwMDjJ13DQAAAABJRU5ErkJggg==";
    let mut m = opened(1, 3);
    assert_eq!(open(&m).preview(), "m3");
    page(&mut m, &[with_file(30, "photos.zip", "rcvInvitation")]);
    assert_eq!(open(&m).preview(), "file photos.zip");
    page(&mut m, &[picture(png).replace(r#""itemId":20"#, r#""itemId":31"#)]);
    assert_eq!(open(&m).preview(), "picture");
    let mine = item(32, "").replace("directRcv", "directSnd").replace("rcvRead", "sndSent");
    page(&mut m, &[mine.replace(r#""content":"#, r#""file":{"fileId":32,"fileName":"a.txt","fileSize":3,"fileStatus":{"type":"sndStored"}},"content":"#)]);
    assert_eq!(open(&m).preview(), "you: file a.txt");
}

/// A file on its way out is said to be sending, and sent only once the file
/// server has all of it.
#[test]
fn a_file_is_sent_only_once_it_is_whole() {
    let mut m = opened(1, 3);
    for (state, said) in
        [("sndStored", "sending"), ("sndTransfer", "sending"), ("sndComplete", "sent")]
    {
        page(&mut m, &[with_file(20, "notes.txt", state)]);
        let f = open(&m).items.iter().find(|i| i.id == 20).unwrap().file.clone().unwrap();
        assert_eq!(file_line(&f), format!("file notes.txt (12 bytes), {said}"), "{state}");
    }
}
