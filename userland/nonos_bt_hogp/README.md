# nonos_bt_hogp

HID over GATT for an LE-only host (Decision 21). It follows HOGP 1.0 and
HIDS 1.0, over the ATT protocol and GATT of the Bluetooth Core
Specification 5.4 (Vol 3, Parts F and G).

The host starts as a **Boot Host** and upgrades keyboards and mice to
report mode where it can:
- It reads the boot keyboard and boot mouse input reports, whose layout
  the USB HID specification fixes (HID 1.11, Appendix B).
- A keyboard service with a Report Map is taken to Report Protocol Mode
  when its map parses within fixed bounds and lays out a report of
  Keyboard page keys. That brings the keys a boot report cannot carry:
  more than six at once, and Mute, Volume Up and Volume Down.
- A service with a boot mouse is upgraded the same way when its map lays
  out a relative pointer. That brings the wheel. Each axis is clamped to
  what a boot mouse report carries, one signed octet.
- A service with no boot reports, as a second HID service often is (HOGP
  1.0 lets a device hold several), has only report mode. It is read by
  its map when that lays out keys or a relative pointer, beside a boot
  service or alone.
- Every other service stays in Boot Protocol Mode, and so does a keyboard
  whose map is malformed, too long, unreadable or of no use. Boot mode
  needs no map, so a crafted map can at worst cost a peripheral its
  volume keys and its wheel.

| Module | What it holds |
|---|---|
| `host` | `Host`, the GATT client as a state machine. It is fed the peripheral ATT PDUs and the time. Each call returns the PDUs to send on CID 0x0004, the input events, and how discovery ended. |
| `report::map` | The Report Map parser (HID 1.11, 6.2.2) into a `Layout`, the decoding of an input report into the keys held, and the LED output report. |
| `report` | `Keyboard` and `Mouse` turn boot reports into `Input` events: key and button down and up, and relative motion. `Locks` keeps the Num, Caps and Scroll Lock state. Keys are HID Keyboard page usages, so a capsule maps them with the same keymap as the USB keyboard driver. |
| `server` | the attribute database of the host, and the answer to each request the peripheral sends (Vol 3, Part F, 3.4). |
| `uuids` | The UUIDs and characteristic properties it looks for and serves. |

Discovery and configuration run in this order:
0. Ask for a larger ATT_MTU (below).
1. Find the HID services (UUID 0x1812) with Find By Type Value. At most
   4 are kept; any past them are left unread, as Battery Services are.
2. Read the characteristic declarations of each service with Read By Type.
3. Keep the boot keyboard input (0x2A22) and boot mouse input (0x2A33)
   reports that can notify, Protocol Mode (0x2A4E), and the boot keyboard
   output reports (0x2A32) that take Write Without Response.
   For report mode it also keeps the Report Map (0x2A4B) and up to 16
   Reports (0x2A4D).
4. Look at report mode for each service worth it (below).
5. Find the CCCD of each boot report with Find Information, within its own
   characteristic.
6. Write each Protocol Mode with a Write Command: 1 (report) for an
   upgraded service, 0 (boot) for the rest.
7. Write 0x0001 to each CCCD with a Write Request, one at a time.

After that, notifications on the report handles become events.

## Parts

- [The ATT_MTU and report mode](docs/report_mode.md)
- [The battery client](docs/battery.md)
- [Lock LEDs, security, errors and the attribute server](docs/host.md)
