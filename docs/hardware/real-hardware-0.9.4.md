# What to check on real hardware for 0.9.4

The checks 0.9.4 needs on a real machine because no emulator can show them:
a jack, a charger, an access point that goes away and a radio. Each says
what to do and what a pass looks like. Do them on a `standard-dev` image of
one commit, on a boot that keeps data, after the boot part of
[the real-hardware checklist](real-hardware-checklist.md); send the logs
back as it says. None of these has passed on a real machine with 0.9.4 yet.

## The headphone jack

On a laptop or desktop whose sound is HD Audio.

1. Start a song in Music, loud enough to hear from the speakers.
2. Plug headphones into the jack. In the Terminal, `log hda`.
3. Unplug them.

A pass: the sound moves to the headphones and the speakers go quiet when
they go in, and comes back on the speakers when they come out. The log
says `[HDA] headphones in, speakers off`, then
`[HDA] headphones out, speakers on`. Settings, Sound, `Output device` names
the jack, for example `Speakers and headphone jack`
([Sound and media](../using/audio.md)). Send back `log hda audio > audio.txt`.

## The charger, plugged in and out while running

On a laptop with a battery, as in
[Battery, AC and lid](real-hardware-checklist-power-clock.md).

1. With the charger out, note the battery on the bar and the Power line in
   Proofs, System.
2. Plug the charger in and wait a minute.
3. Unplug it and wait a minute.

A pass: within a minute of plugging in, the bar adds Charging and Proofs
says `charging, on mains`; a full battery on the charger says its number
and not charging. Within a minute of unplugging, Charging goes and Proofs
says `discharging, off mains`. Note how many seconds each change took.

## A saved network that goes away and comes back

On any machine whose Wi-Fi joins, with a real access point you can turn off.

1. Join your access point in Settings, Wi-Fi, so it is saved.
2. Turn the access point off.
3. Wait a minute, then turn it back on. Press nothing.

A pass: while it is off the network row reads `Network lost`, with
`Out of range or turned off; it joins again once it is back` under it,
and the link row reads `Lost <name>; joins again once it is back`. Once the
access point is back, the machine joins it again on its own, the link row
reads `Rejoined <name>`, and a page loads in the browser
([Wi-Fi errors](../using/wifi-and-networking/errors.md)). Note how long the
rejoin took after the access point came back.

## Realtek Wi-Fi scans

On a laptop with a Realtek RTL8821CE, RTL8822CE or RTL8852BE card. The
RTL8821CE has joined on one laptop before; the other two have never run on
their card.

1. Open Settings, Wi-Fi, and wait.
2. In the Terminal, `log rtl8821ce`, `log rtl8822ce` or `log rtl8852be`.

A pass: within about ten seconds the panel lists the networks in range,
with the adapter named; a join of WPA2, then WPA3 where offered, reads
Joined and a page loads. The bring-up lines each card must print, and
what to send back, are in
[the Realtek checklist](real-hardware-checklist-realtek-wifi.md).

## MediaTek Wi-Fi scans

On a laptop with a MediaTek MT7921 or MT7922 card, which has never run on
its card.

1. Open Settings, Wi-Fi, and wait.
2. In the Terminal, `log mt7921`.

A pass: within about ten seconds the panel lists the networks in range on
2.4 and 5 GHz, and a join reads Joined. If it lists none, keep the log: its
status words say whether the firmware ever granted the radio a channel.
The lines to look for, in order, are in
[the MediaTek checklist](real-hardware-checklist-mediatek.md).
