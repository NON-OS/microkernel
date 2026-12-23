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

"""The menu as state and keys, with no terminal in it: the sections and
their items, what each item needs and what needs it, undo, the difference
from the saved .nonos-config, search, and the overlays. view.py draws it;
tui.py feeds it keys from curses, and the tests feed it keys directly."""

from . import DEV_OPTINS, GPUS, IOMMUS, SMPS
from .catalogue import BUSES, OTHER_BUS, bus_of, needs_one_of

SECTIONS = ("Profile", "System capsules", "Drivers", "Network", "Applications",
            "Hardware", "Security", "Proofs", "Build")
AREA_OF = {"System capsules": "System capsules", "Network": "Network stack", "Applications": "Applications"}
REQUIRED = ("required: without it the system has no trust root, storage or policy to attest against "
            "(MANDATORY, tools/nonos_config/catalogue.py)")
FIELDS = ("smp", "iommu", "gpu", "attest", "kernel_attest")
NAMES = {"smp": "CPUs for a boot", "iommu": "Emulated IOMMU", "gpu": "Display",
         "attest": "Capsule attestation", "kernel_attest": "Kernel self-attestation"}


class Item:
    def __init__(self, kind, key, label, section, help_lines=(), group=""):
        self.kind = kind          # capsule, choice, switch, dev, seed, info or heading
        self.key = key
        self.label = label
        self.section = section
        self.help = list(help_lines)
        self.group = group

    def words(self):
        return " ".join([self.key, self.label, self.group] + [t for _, t in self.help]).lower()


class Model:
    def __init__(self, choice, meta, needs, seeds, version="", reseed=None, profile="custom"):
        self.c = choice
        self.meta = meta
        self.reseed = reseed
        self.version = version
        self.profile = profile
        feature_slug = {m.feature: s for s, m in meta.items() if m.feature}
        self.needs = {}
        for s, m in meta.items():
            self.needs[s] = [feature_slug[f] for f in needs.get(m.feature, []) if f in feature_slug and f != m.feature]
        self.known = {s for slugs in choice.areas.values() for s, _ in slugs}
        self.sections = [(name, self._items(name, seeds)) for name in SECTIONS]
        self.section = SECTIONS.index("System capsules")
        self.cursor = {name: self._first(items) for name, items in self.sections}
        self.focus = "list"
        self.help_top = 0
        self.query = None        # None: no search; "" or text: filtering
        self.typing = False
        self.overlay = None      # help, diff, quit or ("off", slug, others)
        self.message = ""
        self.undo_stack = []
        self.saved = self.snapshot()

    # The items of each section.
    def _capsule(self, slug, section, group=""):
        m = self.meta.get(slug)
        label = slug
        lines = []
        if m:
            if m.about:
                lines.append(("", m.about))
            lines += [("Feature", m.feature or "none: the store carries it")]
            if m.handle:
                lines.append(("Service", m.handle))
            if m.caps:
                lines.append(("Capabilities", f"{m.caps} (CAPSULE_REQUIRED_CAPS)"))
        if section == "Drivers":
            lines.append(("Bus", bus_of(slug)))
        need = self.needs.get(slug, [])
        if need:
            lines.append(("Needs", ", ".join(need)))
        one = needs_one_of(slug)
        if one:
            lines.append(("Needs one of", ", ".join(one)))
        if slug in self.c.mandatory:
            lines.append(("Locked", REQUIRED))
        if m and m.dev_only:
            lines.append(("Development only", "only a development seal enrolls it (CAPSULE_DEV_ONLY)"))
        if m:
            lines.append(("Source", m.source))
        return Item("capsule", slug, label, section, lines, group)

    def _items(self, name, seeds):
        c = self.c
        if name == "Profile":
            out = [Item("seed", "full", "full", name, [("", "Start again from every capsule of the catalogue."),
                                                        ("", "Undo (u) takes it back.")]),
                   Item("seed", "minimal", "minimal", name, [("", "Start again from the required capsules alone."),
                                                              ("", "Undo (u) takes it back.")])]
            for pname, about, loader, kernel in seeds:
                out.append(Item("seed", pname, pname, name, [
                    ("", about[:1].upper() + about[1:] + "."),
                    ("Kernel", " ".join(kernel)),
                    ("Loader", loader),
                    ("Here", "the menu starts again from its kernel features; what the profile drops and its "
                             "loader stay those of the nix build (tools/nix/config.nix)"),
                    ("", "Undo (u) takes it back.")], "profile"))
            return out
        if name in AREA_OF:
            return [self._capsule(s, name) for s, _ in sorted(c.areas.get(AREA_OF[name], []))]
        if name == "Drivers":
            drivers = [s for s, _ in c.areas.get("Drivers", [])]
            out = []
            for bus in [b for b, _ in BUSES] + [OTHER_BUS]:
                mine = sorted(s for s in drivers if bus_of(s) == bus)
                if mine:
                    out.append(Item("heading", bus, bus, name))
                    out += [self._capsule(s, name, bus) for s in mine]
            return out
        if name == "Hardware":
            return [
                Item("choice", "smp", NAMES["smp"], name, [
                    ("", "The CPUs make boot, qemu and dev-boot give the machine; empty is the default of nonos-qemu."),
                    ("Values", "1 to 256, the MAX_CPUS of the kernel (src/smp/constants.rs)"),
                    ("Saved as", "NONOS_BOOT_SMP; SMP= on the command line wins")]),
                Item("choice", "iommu", NAMES["iommu"], name, [
                    ("", "An emulated VT-d (intel) or AMD-Vi (amd) with interrupt remapping, so the IOMMU code runs under QEMU."),
                    ("QEMU", "intel-iommu or amd-iommu, intremap=on (tools/nonos_qemu/iommu.py)"),
                    ("Saved as", "NONOS_BOOT_IOMMU; IOMMU= on the command line wins")]),
                Item("choice", "gpu", NAMES["gpu"], name, [
                    ("", "virtio-gpu, the firmware framebuffer alone (gop), or the Bochs display (bga)."),
                    ("QEMU", "the gpu lanes of tools/nonos_qemu/lane_devices.py"),
                    ("Saved as", "NONOS_BOOT_GPU; GPU= on the command line wins")]),
            ]
        if name == "Security":
            out = [Item("dev", o, f"nonos-dev-{o}", name, [
                ("", "A development opt-in: " + (
                    "a device no IOMMU domain confines may still be claimed." if o == "unconfined-dma" else
                    "a device is claimed where no unit remaps its interrupts.")),
                ("Where", "make dev-image alone; make image builds with nonos-production and the kernel refuses it there"),
                ("Source", "src/memory/iommu/dev_unconfined.rs" if o == "unconfined-dma" else
                 "src/memory/iommu/dev_unremapped.rs")]) for o in DEV_OPTINS]
            out.append(Item("info", "rollback", f"Anti-rollback index {c.rollback}", name, [
                ("", "The floor a signed image must meet; the TPM monotonic counter refuses anything older."),
                ("Locked", "kept as it was: the menu never changes it")]))
            return out
        if name == "Proofs":
            return [
                Item("switch", "attest", NAMES["attest"], name, [
                    ("", "Every spawn is gated on a post-quantum STARK proof that the capsule is enrolled under the policy root."),
                    ("Saved as", "NONOS_ATTEST")]),
                Item("switch", "kernel_attest", NAMES["kernel_attest"], name, [
                    ("", "The loader checks the STARK proof of the kernel itself before it jumps to it."),
                    ("Saved as", "NONOS_STARK_KERNEL_ATTEST")]),
            ]
        return [
            Item("info", "image", "make image", name, [
                ("", "Builds what .nonos-config describes through the from-config lane, signed with the local development key."),
                ("Boot", "make nonos-mk-run-from-config")]),
            Item("info", "dev-image", "make dev-image", name, [
                ("", "The development twin of a profile, with throwaway keys; it takes the development opt-ins."),
                ("Boot", "make dev-boot, with the machine of the Hardware section")]),
            Item("info", "signing", "Signing: local development key", name, [
                ("", "Shown only: neither image is a release, and the menu never selects a key."),
                ("Release", "make build, then make seal with the release keys")]),
        ]

    @staticmethod
    def _first(items):
        return next((i for i, it in enumerate(items) if it.kind != "heading"), 0)

    # State.
    def snapshot(self):
        c = self.c
        return (frozenset(c.on), c.smp, c.iommu, c.gpu, c.attest, c.kernel_attest, frozenset(c.dev))

    def restore(self, snap):
        c = self.c
        on, c.smp, c.iommu, c.gpu, c.attest, c.kernel_attest, dev = snap
        c.on, c.dev = set(on), set(dev)

    def _change(self):
        self.undo_stack.append(self.snapshot())

    def undo(self):
        if not self.undo_stack:
            self.message = "nothing to undo"
            return
        self.restore(self.undo_stack.pop())
        self.message = "undone"

    def mark_saved(self):
        self.saved = self.snapshot()
        self.message = "saved to .nonos-config"

    def diff(self):
        """The changes from the saved file, one line each: + on, - off, ~ field."""
        now, was = self.snapshot(), self.saved
        out = [f"+ {s}" for s in sorted(now[0] - was[0])] + [f"- {s}" for s in sorted(was[0] - now[0])]
        for i, f in enumerate(FIELDS, start=1):
            if now[i] != was[i]:
                show = (lambda v: ("on" if v else "off") if f in ("attest", "kernel_attest") else (v or "default"))
                out.append(f"~ {NAMES[f]}: {show(was[i])} -> {show(now[i])}")
        out += [f"+ nonos-dev-{o}" for o in sorted(now[6] - was[6])]
        out += [f"- nonos-dev-{o}" for o in sorted(was[6] - now[6])]
        return out

    def summary(self):
        return len(self.c.on & self.known), len(self.known), len(self.diff())

    # Dependencies.
    def wanted(self, slug):
        """What turning `slug` on also turns on, in order."""
        out, todo = [], [slug]
        while todo:
            s = todo.pop(0)
            for n in self.needs.get(s, []):
                if n not in self.c.on and n not in out and n != slug:
                    out.append(n)
                    todo.append(n)
            one = [o for o in needs_one_of(s) if o in self.known]
            if one and not any(o in self.c.on or o in out for o in one):
                out.append(one[0])
                todo.append(one[0])
        return out

    def needed_by(self, slug):
        """The capsules on that would lose what they need if `slug` went off."""
        on = self.c.on - {slug}
        out = [s for s in sorted(on) if slug in self.needs.get(s, [])]
        for s in sorted(on):
            one = needs_one_of(s)
            if slug in one and not any(o in on for o in one) and s not in out:
                out.append(s)
        return out

    def toggle(self, slug):
        c = self.c
        if slug in c.mandatory:
            self.message = f"{slug} is locked: {REQUIRED.split(':')[0]}"
            return
        if slug in c.on:
            others = self.needed_by(slug)
            if others:
                self.overlay = ("off", slug, others)
                return
            self._change()
            c.on.discard(slug)
            self.message = f"{slug} off"
            return
        also = self.wanted(slug)
        self._change()
        c.on |= {slug, *also}
        self.message = f"{slug} on" + (f", and what it needs: {', '.join(also)}" if also else "")

    def confirm_off(self, yes):
        _, slug, others = self.overlay
        self.overlay = None
        if not yes:
            self.message = f"{slug} kept on"
            return
        self._change()
        self.c.on -= {slug, *others}
        self.message = f"{slug} off, and what needed it: {', '.join(others)}"

    def cycle(self, field):
        values = {"smp": SMPS, "iommu": IOMMUS, "gpu": GPUS}[field]
        now = getattr(self.c, field)
        self._change()
        setattr(self.c, field, values[(values.index(now) + 1) % len(values)] if now in values else values[0])
        self.message = f"{NAMES[field]}: {getattr(self.c, field) or 'default'}"

    def switch(self, field):
        self._change()
        setattr(self.c, field, getattr(self.c, field) ^ 1)
        self.message = f"{NAMES[field]} {'on' if getattr(self.c, field) else 'off'}"

    def dev(self, opt):
        self._change()
        self.c.dev ^= {opt}
        self.message = f"nonos-dev-{opt} {'on' if opt in self.c.dev else 'off'} (make dev-image only)"

    def seed(self, name):
        if self.reseed is None:
            return
        self._change()
        self.reseed(name)
        self.profile = name
        self.message = f"started again from {name}"

    # What the list pane shows.
    def name(self):
        return self.sections[self.section][0]

    def items(self):
        if self.query is not None:
            q = self.query.lower()
            return [it for _, items in self.sections for it in items
                    if it.kind != "heading" and (not q or q in it.words())]
        return self.sections[self.section][1]

    def current(self):
        items = self.items()
        if not items:
            return None
        i = min(self.cursor.get(self._key(), 0), len(items) - 1)
        return items[i]

    def _key(self):
        return "/search" if self.query is not None else self.name()

    def state(self, it):
        """The value shown beside an item."""
        c = self.c
        if it.kind == "capsule":
            return "locked" if it.key in c.mandatory else ("on" if it.key in c.on else "off")
        if it.kind == "choice":
            return getattr(c, it.key) or "default"
        if it.kind == "switch":
            return "on" if getattr(c, it.key) else "off"
        if it.kind == "dev":
            return "on" if it.key in c.dev else "off"
        return ""

    def move(self, step):
        if self.focus == "side":
            self.section = (self.section + step) % len(self.sections)
            self.help_top = 0
            return
        if self.focus == "help":
            self.help_top = max(0, self.help_top + step)
            return
        items = self.items()
        if not items:
            return
        i = self.cursor.get(self._key(), 0)
        for _ in range(len(items)):
            i = max(0, min(len(items) - 1, i + step))
            if items[i].kind != "heading":
                break
            if i in (0, len(items) - 1):
                step = -step
        self.cursor[self._key()] = i
        self.help_top = 0

    def act(self):
        it = self.current()
        if it is None:
            return
        if it.kind == "capsule":
            self.toggle(it.key)
        elif it.kind == "choice":
            self.cycle(it.key)
        elif it.kind == "switch":
            self.switch(it.key)
        elif it.kind == "dev":
            self.dev(it.key)
        elif it.kind == "seed":
            self.seed(it.key)
        else:
            self.message = it.help[0][1] if it.help else ""

    def key(self, k):
        """Take one key; return "save" or "quit" when the menu should do so."""
        if isinstance(self.overlay, tuple):
            if k in ("y", "Y"):
                self.confirm_off(True)
            elif k in ("n", "N", "esc", "q"):
                self.confirm_off(False)
            return None
        if self.overlay == "quit":
            if k in ("S",):
                self.overlay = None
                return "save-quit"
            if k in ("q", "y", "Y"):
                return "quit"
            self.overlay = None
            return None
        if self.overlay in ("help", "diff"):
            self.overlay = None
            return None
        if self.typing:
            if k in ("enter", "tab"):
                self.typing = False
                self.focus = "list"
            elif k == "esc":
                self.typing, self.query = False, None
            elif k == "backspace":
                self.query = self.query[:-1]
            elif len(k) == 1 and k.isprintable():
                self.query += k
            self.cursor["/search"] = 0
            return None
        if k in ("up", "k"):
            self.move(-1)
        elif k in ("down", "j"):
            self.move(1)
        elif k in ("pgup",):
            self.move(-10)
        elif k in ("pgdn",):
            self.move(10)
        elif k in ("left", "h"):
            self.focus = "side" if self.query is None else "list"
        elif k in ("right", "l"):
            self.focus = "list"
        elif k == "tab":
            self.focus = {"side": "list", "list": "help", "help": "side"}[self.focus]
        elif k == "enter":
            if self.focus == "side":
                self.focus = "list"
            else:
                self.act()
        elif k == "space":
            if self.focus != "side":
                self.act()
        elif k == "/":
            self.query = self.query or ""
            self.typing, self.focus = True, "list"
        elif k == "esc":
            if self.query is not None:
                self.query = None
            self.message = ""
        elif k == "?":
            self.overlay = "help"
        elif k == "d":
            self.overlay = "diff"
        elif k == "u":
            self.undo()
        elif k == "S":
            return "save"
        elif k == "q":
            if self.diff():
                self.overlay = "quit"
                return None
            return "quit"
        return None
