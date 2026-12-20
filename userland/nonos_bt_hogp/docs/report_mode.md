# nonos_bt_hogp: the ATT_MTU and report mode

This page covers how the host asks for a larger ATT_MTU and how it decides, per service, to move from boot mode to report mode.

## The ATT_MTU

Before discovery the host sends an Exchange MTU Request (Vol 3, Part F,
3.4.2), offering 247: a 251-octet LE data PDU less the 4-octet L2CAP
header, well within the 512 octets the capsule reassembles. It asks once.

The answer of a server from 23 up to 247 becomes the bearer ATT_MTU. Every
other answer is ignored, never trusted, and the default 23 holds:
- under 23;
- over the offer;
- malformed;
- an error.

The standard would take the smaller of the two for an answer over the
offer. Ignoring it instead costs nothing: every read the host makes goes
on while answers come full, so a server that sends longer answers than
the MTU the host keeps is still read whole. Discovery then goes on as
before. An exchange with no answer ends the bearer at the ATT timeout,
like any other request.

The Exchange MTU Response of the server gives the same 247, so a peer
exchange and the agree of the host. The responses of the server stay within 23,
which any ATT_MTU allows.

## Report mode

A service is worth upgrading only if it has a readable Report Map and a
Report that can notify, and, if it has a boot keyboard or boot mouse
input report, a Protocol Mode to switch it with. Protocol Mode is one per
service, so report mode silences every boot report in it. The service is
upgraded only if its map gives at least one input Report, and replaces
each boot report it has: a boot keyboard by a Report with Keyboard page
keys, a boot mouse by a Report with relative X and Y. A service with no
boot reports needs no write, since it is in report mode from the start;
if it has a Protocol Mode anyway, that is written to report mode.

Each boot report keeps its own keys and buttons, so two boot keyboards,
or two boot mice, in separate services never release those of each other.

For such a service the host:
1. Reads the Report Map with a Read, then Read Blobs from the length so
   far, while each answer fills a response at the bearer ATT_MTU. An empty
   answer, Attribute Not Long or Invalid Offset ends the map. A map past
   512 octets, the most HIDS 1.0 allows, is not read further.
2. Finds each Report Report Reference (0x2908) and CCCD with Find
   Information, within its own characteristic, and reads the Reference:
   one octet of Report ID, one of type.
3. Parses the map. The parser holds every count to a fixed bound: 512
   octets of map, 8 open collections, 4 pushes, 16 usage runs per item,
   64 fields, 16 reports, 512 bits per report, 32 bits per element. It
   refuses long items, reserved items, unpaired collections, pushes and
   usage ranges, Report ID 0, and numbered and unnumbered reports mixed.
4. Upgrades the service if its input Reports that notify and have a
   CCCD replace each of its boot reports, as above. Those Reports, and
   any that hold Consumer keys, replace the boot input reports. The
   output Reports whose fields carry LED usages replace the boot output
   report.

An input report then becomes the keys it holds: modifier and key bits,
key arrays counted from their Logical Minimum, and Mute, Volume Increment
and Volume Decrement as the Keyboard page Mute, Volume Up and Volume
Down. A report shorter than its layout, a report with ErrorRollOver,
POSTFail or ErrorUndefined, or one holding more than 32 keys changes
nothing, as a phantom boot report does not.

A pointer report becomes buttons 1 to 3 from the Button page, then
relative X, Y and Wheel from the Generic Desktop page. Absolute axes, as
a tablet has, are not read, so a tablet keeps boot mode. A value outside
the logical extent of its field counts as none. Each axis is clamped to −128
to 127, the range of the boot report, so a report-mode pointer cannot move
further in one report than a boot one. Motion comes first, then the
wheel as `Input::Wheel` with the sign of HID (positive away from the user),
then the buttons that changed.

Anything the peripheral gets wrong while report mode is looked at leaves
the service in boot mode, not failed: a refused read, a descriptor out of
place, a Reference of the wrong length, a map that does not parse. Two
things still end discovery as anywhere: a response to no request, and a
security error, which asks for pairing.
