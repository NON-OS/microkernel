// NONOS Operating System (AGPL-3.0-or-later)
//! Files in the forms macOS keeps them, made here with nothing of Apple in
//! them, for the tests of the installer and the proofs that read its blocks
//! back (userland/apple_stage1_proofs).

/// The list of a trackpad image: a value that comes again by `IDREF`,
/// numbers in hexadecimal, data, and one interface beside the recorder.
pub const LIST: &str = r#"<dict ID="0"><key>C1FD1,4</key><array ID="1"><dict ID="2"><key>Type</key><string ID="3">Config</string><key>Config</key><dict ID="4"><key>Interface Config</key><array ID="5"><dict ID="6"><key>bInterfaceNumber</key><integer size="32" ID="7">0x2</integer><key>A &amp; B</key><string ID="8">thirty characters of this text.</string></dict><dict ID="9"><key>HIDRecorder Descriptor</key><data ID="10">AQID</data><key>bInterfaceNumber</key><integer IDREF="7"/></dict></array></dict></dict><dict ID="11"><key>Type</key><string ID="12">Binary</string><key>Address</key><integer size="32" ID="13">0x20001000</integer><key>Length</key><integer size="32" ID="14">0x1ff</integer><key>Crc</key><integer size="32" ID="15">0x80</integer><key>On</key><true/><key>Off</key><false/><key>Payload</key><data ID="16">3q2+7w==</data></dict></array><key>C1FB9,9</key><array/></dict>"#;

/// `LIST` as the kernel takes it, written out by hand from the form
/// trackpad.rs describes.
pub const PAYLOAD: &[&[u8]] = &[
    b"\x82\xa2\x65Type\0\x67Config\0\x67Config\0\xa1\x71Interface Config\0\x82",
    // The number of the interface is byte 63, left zero for the kernel.
    b"\xa2\x71bInterfaceNumber\0\x00\x66A & B\0\x78\x20thirty characters of this text.\0",
    b"\xa2\x77HIDRecorder Descriptor\0\xd3\xd3\xd3\x59\x00\x03\x01\x02\x03",
    b"\x71bInterfaceNumber\0\x02",
    b"\xa7\x65Type\0\x67Binary\0\x68Address\0\x1a\x20\x00\x10\x00",
    b"\x67Length\0\x19\x01\xff\x64Crc\0\x18\x80\x63On\0\xf5\x64Off\0\x00",
    b"\x68Payload\0\x59\x00\x04\xde\xad\xbe\xef",
];
pub const NUMBER_AT: usize = 63;

/// One DER element.
pub fn element(tag: u8, value: &[u8]) -> Vec<u8> {
    let mut out = vec![tag];
    if value.len() >= 0x80 {
        let len = value.len().to_be_bytes();
        let short = &len[len.iter().position(|&b| b != 0).unwrap()..];
        out.push(0x80 + short.len() as u8);
        out.extend(short);
    } else {
        out.push(value.len() as u8);
    }
    out.extend(value);
    out
}

/// An IM4P of `kind` holding `bytes`, then `tail` as it is.
pub fn im4p(kind: &str, bytes: &[u8], tail: &[u8]) -> Vec<u8> {
    let strings = ["IM4P", kind, "made for a test"].map(|s| element(0x16, s.as_bytes()));
    element(0x30, &[strings.concat(), element(4, bytes), tail.to_vec()].concat())
}

fn plist(body: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST \
         1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\">\n\
         <dict>{body}</dict>\n</plist>\n"
    )
}

pub fn system_version(version: &str, build: &str) -> String {
    plist(&format!(
        "<key>ProductBuildVersion</key><string>{build}</string><key>ProductVersion</key><string>\
         {version}</string>"
    ))
}

/// One identity: the machine, its chip and build, and its trackpad image
/// with `flags` beside the path.
pub fn identity(class: &str, chip: &str, build: &str, image: Option<(&str, &str)>) -> String {
    let entry = image.map_or(String::new(), |(path, flags)| {
        format!(
            "<key>Multitouch</key><dict><key>Digest</key><data>AAEC</data><key>Info</key><dict>\
             {flags}<key>Path</key><string>{path}</string></dict></dict>"
        )
    });
    format!(
        "<dict><key>ApChipID</key><string>{chip}</string><key>Info</key><dict><key>BuildNumber\
         </key><string>{build}</string><key>DeviceClass</key><string>{class}</string></dict>\
         <key>Manifest</key><dict>{entry}</dict></dict>"
    )
}

pub const FIRMWARE: &str = "<key>IsFUDFirmware</key><true/>";
pub const IMAGE: &str = "Firmware/J813_Multitouch.im4p";

pub fn build_manifest(identities: &[String]) -> String {
    plist(&format!("<key>BuildIdentities</key><array>{}</array>", identities.concat()))
}
