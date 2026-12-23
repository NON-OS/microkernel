// NONOS Operating System (AGPL-3.0-or-later)
// The form: which inputs a check takes, the files chosen in each, and whether
// what the command line refuses as a usage error is missing. The module stays
// the judge of every value; this only spares a run that cannot check.

const HINTS = {
  transcript: "Rebuild the policy root from its transcript, then check each trailer in the slot its path opens. No image needed.",
  capsule: "The spawn gate check: the ELF BLAKE3, the capability word granted and the policy epoch.",
  kernel: "The loader check of the kernel: the image BLAKE3 and the boot epoch.",
  bootloader: "The kernel check of its loader: the PE Authenticode SHA-256 and the boot epoch.",
  device: "An NZKDPRF1 device STARK proof, with any boot root, kernel root or context it must match.",
};

const NAMES = { transcript: "a transcript", root: "a policy root", image: "an image", caps: "a capability word",
  trailers: "a trailer", "device-entries": "a device entry" };

const size = (n) => n < 1024 ? n + " B" : n < 1 << 20 ? (n / 1024).toFixed(1) + " KB" : (n / (1 << 20)).toFixed(1) + " MB";

export function mode(form) {
  return form.elements.mode.value;
}

export function show(form) {
  const m = mode(form);
  for (const el of form.querySelectorAll("[data-for]")) {
    const on = el.dataset.for.split(" ").includes(m);
    el.classList.toggle("off", !on);
    el.classList.toggle("need-it", on && (el.dataset.required || "").split(" ").includes(m));
  }
  form.querySelector("#mode-hint").textContent = HINTS[m];
}

/** The inputs this check cannot run without that are still empty. */
export function missing(form) {
  const empty = [];
  for (const el of form.querySelectorAll(".need-it")) {
    const input = el.querySelector("input");
    const has = input.type === "file" ? input.files.length > 0 : input.value.trim() !== "";
    if (!has) empty.push(NAMES[input.id]);
  }
  return empty;
}

function list(zone) {
  const input = zone.querySelector("input");
  zone.querySelector(".files")?.remove();
  zone.classList.toggle("has", input.files.length > 0);
  if (!input.files.length) return;
  const ul = document.createElement("ul");
  ul.className = "files";
  for (const f of input.files) {
    const li = document.createElement("li");
    li.textContent = f.name;
    const s = document.createElement("small");
    s.textContent = size(f.size);
    li.append(s);
    ul.append(li);
  }
  zone.append(ul);
}

export function wire(form, changed) {
  for (const zone of form.querySelectorAll(".drop")) {
    const input = zone.querySelector("input");
    input.addEventListener("change", () => { list(zone); changed(); });
    zone.addEventListener("dragenter", () => zone.classList.add("over"));
    for (const e of ["dragleave", "drop"]) zone.addEventListener(e, () => zone.classList.remove("over"));
  }
  form.addEventListener("input", changed);
  form.addEventListener("change", (e) => { if (e.target.name === "mode") { show(form); changed(); } });
  show(form);
}

export function clear(form) {
  form.reset();
  for (const zone of form.querySelectorAll(".drop")) list(zone);
  show(form);
}
