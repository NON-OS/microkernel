# nonos_bt_hogp: lock LEDs, security, errors and the attribute server

This page covers how the host drives the lock LEDs, what it needs of link security, the errors that stop it, and the small attribute database it serves to the peripheral.

The host owns the lock state, as with a USB keyboard. A Caps Lock, Num
Lock or Scroll Lock key going down toggles its lock. The new octet (HID
1.11, B.1) then goes to every boot keyboard output report in a Write
Command, so the LEDs never wait on a response. In report mode the LEDs
go in the output report the map lays out, each LED usage on its own bit. `set_locks` takes the
state from the session instead, for a lock changed on another keyboard.
A lock already on when discovery ends is written then.

The ATT bearer must already be encrypted. A peripheral that answers with
an authentication, encryption or key-size error ends discovery with
`HogpError::Security`, so the caller can pair first.

The host stops with an error, and never loops, on any of these:
- a response to no request, or an Error Response naming another request;
- handles that do not move forward;
- a descriptor outside its characteristic;
- 64 declarations in one service, or 512 requests;
- no response within the 30 s ATT transaction timeout.

After a timeout nothing more is sent on the bearer.

A request from the peripheral is answered by `server`, from a small fixed
database that GAP and GATT ask of every LE device:
- the GAP service (0x1800, Vol 3, Part C, 12) with Device Name, "NONOS"
  (12.1), and Appearance, Generic Computer (12.2);
- the GATT service (0x1801, Vol 3, Part G, 7), with no characteristic,
  because the database never changes (7.1).

Every attribute can be read and none written. The server answers
Exchange MTU (with 247), Find Information, Find By Type Value, Read By
Type, Read By Group Type and Read. A Write Request gets Write Not
Permitted. Any other request gets Request Not Supported. Every response
fits the default ATT_MTU of 23. Commands are ignored. Indications are
confirmed.

When the link drops, `disconnected` releases every key and button still
held.

The proofs live in `nonos_bt_hogp_proofs`.
