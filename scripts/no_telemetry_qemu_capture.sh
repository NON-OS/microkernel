#!/bin/sh
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License
# along with this program. If not, see <https://www.gnu.org/licenses/>.
#
# Boot an image with its network captured, then judge every frame the guest
# sent with tools/nonos-pcap-egress (tools/nonos_egress/judge.py lists the
# rules): no DNS, NTP or discovery packet, no IPv6, no ethertype but IPv4 and
# ARP, no burned-in MAC, no DHCP option or address that names the machine,
# and no peer, TLS name or HTTP host but the pinned bootstrap the committed
# allow-list (tools/nonos_egress/allowlist.json) names, and the relays its
# authorities' consensus names.
#
# A networked boot of this design is not silent: DHCP, and the Nym and Tor
# clients reaching their directories, go out on every boot. A capture with no
# guest frame is EMPTY, and one with no DHCP or no pinned peer reached is
# INCOMPLETE: neither passes. So does a boot that stopped before its time.
#
#   NONOS_NO_TELEMETRY_IMAGE    a sealed nonos.img to boot headless through
#                               tools/nonos-qemu (development images included)
#   NONOS_NO_TELEMETRY_BOOT_CMD a boot command of your own, which must write
#                               the egress to $NONOS_NO_TELEMETRY_PCAP and the
#                               ingress beside it as -in.pcap, and exit 0 only
#                               when the boot ran its course
#   NONOS_NO_TELEMETRY_TIMEOUT  seconds the boot runs (default 180)
#   NONOS_NO_TELEMETRY_EXPECT   a serial line to wait for instead of the timeout
#   NONOS_QEMU_LANES            tools/nonos-qemu lanes, space separated. A
#                               release image refuses device DMA without an
#                               IOMMU, so under QEMU give it `iommu=intel`.
#   NONOS_NO_TELEMETRY_LINK_DOWN  link changes, space separated AT:DOWN: the
#                               guest link goes down AT seconds into the
#                               capture for DOWN seconds (tools/nonos_qemu/
#                               link_change.py). The capture then starts at
#                               NONOS_NO_TELEMETRY_EXPECT, which it needs, and
#                               lasts NONOS_NO_TELEMETRY_TIMEOUT seconds
#   NONOS_NO_TELEMETRY_BOOT_SECS  with link changes, seconds the expected line
#                               may take to appear (default 900)
#
# With link changes, the capture after each return of the link (-upN.pcap) is
# judged as well, against the whole ingress, so relays learned before the
# change still count, and resumed: a relay the guest goes back to counts as
# the peer it reached. Each must pass on its own, which shows the guest came
# back and what it sent then. Every frame is judged in the whole capture too.
# The boot before the expected line is not captured; a run without link
# changes covers it.
#
# Exit 0 pass, 1 a leak (the report names it), 2 no capture or allow-list to
# judge by, 3 empty, 4 incomplete, 5 the boot stopped before its time.
set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$ROOT"

out=${NONOS_NO_TELEMETRY_OUT:-target/no-telemetry}
timeout_secs=${NONOS_NO_TELEMETRY_TIMEOUT:-180}
pcap=${NONOS_NO_TELEMETRY_PCAP:-$out/qemu-net.pcap}
report=$out/report.json
image=${NONOS_NO_TELEMETRY_IMAGE:-}
boot_cmd=${NONOS_NO_TELEMETRY_BOOT_CMD:-}

ingress=${pcap%.pcap}-in.pcap
expect=${NONOS_NO_TELEMETRY_EXPECT:-}
link_down=${NONOS_NO_TELEMETRY_LINK_DOWN:-}
boot_secs=${NONOS_NO_TELEMETRY_BOOT_SECS:-900}
segments=${pcap%.pcap}

mkdir -p "$out" "$(dirname "$pcap")"

# The pinned peers come from the committed allow-list, which a reviewer read;
# the sources saying otherwise stops the run until the list is committed anew.
if ! python3 tools/nonos-pcap-egress --check-allowlist; then
  printf '{"status":"gap","reason":"allow-list differs from the sources"}\n' > "$report"
  exit 2
fi
gap() {
  printf '{"status":"gap","reason":"%s"}\n' "$1" > "$report"
  printf '%s\n' "no-telemetry capture: GAP $1"
  exit 2
}
if [ -n "$link_down" ] && [ -z "$expect" ]; then
  gap "link changes need NONOS_NO_TELEMETRY_EXPECT, the line the capture starts at"
fi
if [ -n "$link_down" ] && [ -z "$boot_cmd" ] && [ -z "$image" ]; then
  gap "link changes need NONOS_NO_TELEMETRY_IMAGE or a boot command that makes them"
fi
rm -f "$pcap" "$ingress" "$report" "$segments"-up*.pcap "$segments-links.json" "$out"/report-up*.json

lanes=""
for l in ${NONOS_QEMU_LANES:-}; do lanes="$lanes --lane $l"; done
if [ -n "$expect" ]; then lanes="$lanes --expect '$expect'"; fi
run_secs=$timeout_secs
if [ -z "$boot_cmd" ] && [ -n "$image" ] && [ -n "$link_down" ]; then
  for l in $link_down; do lanes="$lanes --link-down $l"; done
  boot_cmd="python3 tools/nonos-qemu --image '$image' --fresh --headless --serial '$out/serial.log' --timeout $boot_secs --capture-seconds $timeout_secs --capture '$pcap'$lanes"
  run_secs=$((boot_secs + timeout_secs))
fi
if [ -z "$boot_cmd" ] && [ -n "$image" ]; then
  boot_cmd="python3 tools/nonos-qemu --image '$image' --fresh --headless --serial '$out/serial.log' --timeout $timeout_secs --capture '$pcap'$lanes"
fi
if [ -z "$boot_cmd" ]; then
  boot_cmd="make QEMU_NET_CAPTURE=$pcap nonos-mk-run-serial-net"
fi

set +e
if command -v timeout >/dev/null 2>&1; then
  timeout "$((run_secs + 60))" sh -c "$boot_cmd"
elif command -v gtimeout >/dev/null 2>&1; then
  gtimeout "$((run_secs + 60))" sh -c "$boot_cmd"
else
  perl -e 'alarm shift; exec @ARGV or die "exec failed: $!"' "$((run_secs + 60))" sh -c "$boot_cmd"
fi
rc=$?
set -e

if [ ! -s "$pcap" ] || [ ! -s "$ingress" ]; then
  printf '{"status":"gap","reason":"no capture","exit":%s,"pcap":"%s"}\n' "$rc" "$pcap" > "$report"
  printf '%s\n' "no-telemetry capture: GAP no capture written (boot exit $rc)"
  exit 2
fi

set +e
python3 tools/nonos-pcap-egress "$pcap" --ingress "$ingress" --json "$report"
verdict=$?
set -e
# tools/nonos-qemu exits 0 only for a boot still running at the timeout, or
# one that printed --expect; anything else stopped before its time.
if [ "$rc" -ne 0 ] && [ "$verdict" -le 1 ]; then
  printf '%s\n' "no-telemetry capture: STOPPED the boot exited $rc before its time (report $report)"
  exit 5
fi
say() {
  case $1 in
    0) printf '%s\n' "no-telemetry capture: ${3:-}PASS (report $2)" ;;
    1) printf '%s\n' "no-telemetry capture: ${3:-}FAIL (report $2)" ;;
    3) printf '%s\n' "no-telemetry capture: ${3:-}EMPTY the guest sent nothing (report $2)" ;;
    4) printf '%s\n' "no-telemetry capture: ${3:-}INCOMPLETE no DHCP or no pinned peer (report $2)" ;;
    *) printf '%s\n' "no-telemetry capture: ${3:-}GAP the capture could not be read" ;;
  esac
}
n=0
for l in $link_down; do
  n=$((n + 1))
  seg_report=$out/report-up$n.json
  set +e
  python3 tools/nonos-pcap-egress "$segments-up$n.pcap" --ingress "$ingress" --resumed --json "$seg_report"
  seg=$?
  set -e
  say "$seg" "$seg_report" "after link return $n ($l): "
  if [ "$verdict" -eq 0 ]; then verdict=$seg; fi
done
say "$verdict" "$report"
exit "$verdict"
