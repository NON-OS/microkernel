// NONOS Operating System (AGPL-3.0-or-later)
//! The property lists the installer reads: each value as it stands, one that
//! comes again found by its reference, and anything out of form refused
//! whole, at the limits too.

use crate::installer_firmware::plist::{bytes, number, Node, Plist, MAX_DEPTH, MAX_KEYS};

fn refused(text: &str) -> bool {
    Plist::parse(text).is_err()
}

#[test]
fn each_value_is_read_as_it_stands() {
    let text = "<?xml version=\"1.0\"?>\n<!DOCTYPE plist PUBLIC \"a\" \"b\">\n<plist version=\"1.0\">\n\
        <dict>\n<key>a&amp;b</key><string>&lt;x&gt; &quot;&apos;</string><key>n</key>\
        <integer>12</integer><key>t</key><true/><key>f</key><false/><key>d</key><data>\n AQ== </data>\
        <key>l</key><array><string/><date>2026</date><real>1.5</real></array><key>e</key><dict/>\
        </dict></plist>\n";
    let p = Plist::parse(text).unwrap();
    let r = p.root();
    assert_eq!(r.get("a&b").unwrap().text(), Some("<x> \"'"));
    assert_eq!(*r.get("n").unwrap().node(), Node::Integer("12"));
    assert!(r.get("t").unwrap().is_true() && !r.get("f").unwrap().is_true());
    assert_eq!(*r.get("d").unwrap().node(), Node::Data("\n AQ== "));
    let l: Vec<_> = r.get("l").unwrap().items().unwrap().map(|v| v.node().clone()).collect();
    assert_eq!(l, [Node::Text("".into()), Node::Other, Node::Other]);
    assert_eq!(*r.get("e").unwrap().node(), Node::Dict(vec![]));
    assert!(r.get("z").is_none() && r.text().is_none() && r.items().is_none());
}

#[test]
fn a_reference_is_the_value_named_before_it() {
    let p = Plist::parse(
        "<array><string ID=\"1\">x</string><reference IDREF=\"1\"/>\
         <array ID=\"2\"><true/></array><array IDREF=\"2\"/></array>",
    )
    .unwrap();
    let v: Vec<_> = p.root().items().unwrap().collect();
    assert_eq!((v[1].text(), v[1].place()), (Some("x"), v[0].place()));
    assert_eq!(v[3].place(), v[2].place());
    for bad in [
        "<array><string IDREF=\"1\"/><string ID=\"1\">x</string></array>",
        "<array ID=\"1\"><array IDREF=\"1\"/></array>",
        "<array><true ID=\"1\"/><true ID=\"1\"/></array>",
        "<array><true ID=\"1\"/><true ID=\"2\" IDREF=\"1\"/></array>",
        "<array><true ID=\"1\"/><string IDREF=\"1\"></string></array>",
        // One that holds a reference, straight or further down.
        "<array><true ID=\"1\"/><array ID=\"2\"><true IDREF=\"1\"/></array><array IDREF=\"2\"/></array>",
        "<array><true ID=\"1\"/><array ID=\"2\"><array><true IDREF=\"1\"/></array></array>\
         <array IDREF=\"2\"/></array>",
        "<true IDREF=\"1\"/>",
    ] {
        assert!(refused(bad), "{bad}");
    }
}

#[test]
fn a_list_out_of_form_is_refused_whole() {
    for bad in [
        "",
        "<dict>",
        "</dict>",
        "<dict></array>",
        "<dict><key>a</key></dict>",
        "<dict><true/></dict>",
        "<dict><key>a</key><key>b</key></dict>",
        "<dict><key>a</key><true/><key>a</key><true/></dict>",
        "<dict><key ID=\"1\">a</key><true/></dict>",
        "<array><key>a</key></array>",
        "<array>x</array>",
        "<array><!-- x --></array>",
        "<array><?x?></array>",
        "<array><blob/></array>",
        "<true>x</true>",
        "<true/><true/>",
        "<true/>x",
        "<string>a<true/></string>",
        "<string>&#65;</string>",
        "<string>&amp</string>",
        "<string>\r\n</string>",
        "<string>\u{0}</string>",
        "<string a=\"1\">x</string>",
        "<string size=\"1\">x</string>",
        "<data format=\"hex\">00</data>",
        "<string ID=\"\">x</string>",
        "<string ID='1'>x</string>",
        "<plist><true/>",
        "<plist><true/></dict>",
        "<!DOCTYPE plist [<!ENTITY a \"b\">]><true/>",
        "<!DOCTYPE plist [><true/>",
    ] {
        assert!(refused(bad), "{bad:?}");
    }
    let whole = "<plist><dict><key>a</key><array><integer>1</integer></array></dict></plist>";
    assert!(!refused(whole));
    assert!((0..whole.len()).all(|n| refused(&whole[..n])), "cut short anywhere");
}

#[test]
fn depth_and_keys_are_limited() {
    let deep = |n: usize| "<array>".repeat(n) + &"</array>".repeat(n);
    assert!(!refused(&deep(MAX_DEPTH)) && refused(&deep(MAX_DEPTH + 1)));
    let wide = |n: usize| {
        let keys: String = (0..n).map(|i| format!("<key>{i}</key><true/>")).collect();
        format!("<dict>{keys}</dict>")
    };
    assert!(!refused(&wide(MAX_KEYS)) && refused(&wide(MAX_KEYS + 1)));
}

#[test]
fn numbers_and_base64_are_read_strictly() {
    let good = [("0", 0), ("4294967295", u32::MAX), ("0xffffffff", u32::MAX), ("0x1F", 31)];
    good.iter().for_each(|&(t, n)| assert_eq!(number(t), Some(n), "{t}"));
    for bad in ["", "0x", "-1", "+1", " 1", "1f", "4294967296", "0x100000000", "0x-1"] {
        assert_eq!(number(bad), None, "{bad}");
    }
    let good: [(&str, &[u8]); 5] = [
        ("", b""),
        ("AQ==", b"\x01"),
        ("AQI=", b"\x01\x02"),
        ("+/+/", b"\xfb\xff\xbf"),
        ("A Q\nI\tD", b"\x01\x02\x03"),
    ];
    good.iter().for_each(|&(t, b)| assert_eq!(bytes(t).as_deref(), Some(b), "{t}"));
    for bad in ["A", "AQ", "AQI", "A===", "=", "AR==", "AQJ=", "AQ==AQ==", "AQ=A", "AQID=", "A-ID"]
    {
        assert_eq!(bytes(bad), None, "{bad}");
    }
}
