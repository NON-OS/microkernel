# Which USB network adapters work

This page is for someone choosing a USB network adapter, or holding one, who
wants to know whether NØNOS can use it. The short answer: pick an adapter that
offers a class interface, CDC-NCM or CDC-ECM. No adapter has a report from
real hardware yet, so every row below is what the code accepts and its tests
hold, not what was seen to work.

## By kind

| What is plugged in | In the Standard image | What happens |
|---|---|---|
| An adapter with a CDC-NCM interface | yes | The NCM driver takes it ([`find_ncm`](../../../userland/capsule_driver_cdc_ncm/src/ncm/function.rs#L47 "find_ncm")) |
| An adapter with a CDC-ECM interface | yes | The ECM driver takes it ([`find_ecm`](../../../userland/capsule_driver_cdc_ecm/src/ecm/function.rs#L48 "find_ecm")) |
| A phone that shares its connection over USB as RNDIS, NCM or ECM | yes | The driver of that class takes it ([`CONTROL_CLASSES`](../../../userland/capsule_driver_rndis/src/rndis/function.rs#L30 "CONTROL_CLASSES")) |
| ASIX AX88179 or AX88178A that offers only its own interface | no | Nothing takes it: its driver is left out of every image |
| Realtek RTL8153 or RTL8153B that offers only its own interface | no | Nothing takes it: its driver is left out of every image |
| A USB Wi-Fi adapter | no | No driver exists |

The class drivers look through every configuration of a device, not the first
alone ([`bind.rs`](../../../userland/capsule_driver_cdc_ncm/src/ncm/bind.rs#L33 "configs.iter")). So an adapter with an ASIX
or Realtek chip is taken in Standard when one of its configurations is NCM or
ECM. The check below shows whether a model has one. The images and the reason two drivers are left out are on
[USB networking](../../drivers/ethernet/usb-net.md).

## Look at an adapter before buying another

On a Linux machine, with the adapter plugged in:

```
lsusb -v -d VENDOR:PRODUCT | grep -E 'bConfigurationValue|bInterface(Class|SubClass|Protocol)'
```

| A `bInterfaceClass` 2 with | Kind |
|---|---|
| `bInterfaceSubClass` 13, `bInterfaceProtocol` 0 | CDC-NCM |
| `bInterfaceSubClass` 6 | CDC-ECM |
| `bInterfaceSubClass` 2, `bInterfaceProtocol` 255 | RNDIS, which phones also show as class 224, 1, 3 or 239, 4, 1 |

If only `bInterfaceClass` 255 is listed, the adapter speaks the language of
its vendor alone, and the Standard image cannot use it.

## On a Mac with Apple silicon

An adapter needs a USB host first. NØNOS has no driver for the USB-C ports of
the MacBook Air M5 yet, so no adapter works there, whatever its chip
([the M5](../../apple/support.md)). Its Wi-Fi chip has no driver either
([the N1](../../apple/n1.md)).

Once the ports are driven, an NCM adapter is the one to have: the ASIX
AX88179B used as a reference on that machine is bound by macOS as NCM
([the M5 map](../../apple/m5-map-io.md)).

## When an adapter is plugged in and nothing happens

1. Look at Settings, `Network`. It says whether a wired interface came up and
   what the connection waits for ([what the status shows](remember.md)).
2. Try a port on the machine itself, with no hub between.
3. Send a hardware report with the vendor and product ids
   ([how](../../hardware/report.md)). A report that says an adapter does work
   is as useful: there is none yet.

## See also

- [Ethernet and USB tethering](wired.md)
- [What each USB network driver binds](../../drivers/ethernet/usb-net-binding.md)
- [The test list for USB Ethernet](../../hardware/real-hardware-checklist-usb-ethernet.md)
