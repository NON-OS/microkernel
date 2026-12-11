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
"""The receipt as `make build` prints it."""


def enforced(r, e):
    p = print
    p(f"\nwhat the bytes of the kernel hold ({len(e['capsules_in_kernel'])} capsules embedded)")
    p(f"  taken out by the profile: {len(e['taken_out'])} features; present anyway: "
      f"{', '.join(e['taken_out_but_present']) or 'none'}")
    if r["installer"]["carried"]:
        p(f"  installer in the kernel: {'yes' if not e['installer_missing'] else 'MISSING ' + ', '.join(e['installer_missing'])}")
    p(f"  the promises of the profile {'HOLD' if e['holds'] else 'DO NOT HOLD'}")


def show(r, verdict, rows):
    p = print
    p(f"\nNONOS build receipt: {r['name']} at {r['commit']}{' (uncommitted changes)' if r['dirty'] else ''}")
    p(f"  {r['config']['about']}")
    p(f"  loader {r['config']['loader']}, rollback index {r['config']['rollback_index']}, "
      f"network {'in' if r['config']['network'] else 'out'}, installer {'carried' if r['installer']['carried'] else 'not carried'}")
    p("\ntoolchain")
    for k, v in r["toolchain"]["store_paths"].items():
        p(f"  {k:<10} {v}")
    p("\npinned inputs")
    for k, v in r["inputs"]["flake"].items():
        p(f"  {k:<14} {v['rev'][:12]:<12} {v['narHash']}")
    p(f"  {len(r['inputs']['c_sources'])} C sources by sha256, {len(r['inputs']['git_sources'])} git dependency trees, "
      f"{r['inputs']['cargo_locks']['count']} Cargo.lock files ({r['inputs']['cargo_locks']['sha256_of_all'][:16]})")
    arts = r["artifacts"]
    p(f"\nartifacts ({len(arts)} files)")
    for path in ("kernel/nonos-kernel", "bootloader/nonos_boot.efi", "nonos.cdx.json"):
        if path in arts:
            p(f"  {arts[path]}  {path}")
    p(f"  ... and {len(arts) - 3} more, every one in receipts/{r['name']}.json")
    if r["installer"]["carried"]:
        p("\ninstaller")
        for s, h in r["installer"]["capsules"].items():
            p(f"  {h or 'MISSING':<64}  {s}")
    e = r["enforced"]
    if e["holds"] is None:
        p(f"\nthe kernel: {r['config'].get('kernel')}")
        p("  the promises of the profile are held to the bytes of the kernel once it is built")
    else:
        enforced(r, e)
    p("\nwhat the seal enrolls and signs (the release keys; never this build)")
    e = r["seal"]["enrolls"]
    p(f"  kernel {e['kernel'] or r['config'].get('kernel')}")
    p(f"  loader {e['bootloader'] or r['config'].get('bootloader')}")
    p(f"  {e['capsules']} capsules")
    for s in r["seal"]["signs"]:
        p(f"  signs {s}")
    changed = [row for row in rows if not row[3]]
    if changed:
        p("\nagainst the committed receipt")
        for path, a, b, _ in changed[:40]:
            p(f"  {path}\n    was {a}\n    now {b}")
        if len(changed) > 40:
            p(f"  ... {len(changed) - 40} more")
    p(f"\n{verdict}\n")
    p(f"source_date_epoch {r['source_date_epoch']}; the key holder signs it at release:")
    p(f"  ssh-keygen -Y sign -f <release key> -n nonos-receipt receipts/{r['name']}.json")
