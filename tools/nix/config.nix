# nonos.toml, read and checked, turned into what one build needs: the kernel
# cargo features, the bootloader policy and the contents of the store.
#
# A profile is a kind of image, and it sets floors, not defaults: a nonos.toml
# that asks a profile for less than its floor fails to evaluate. The kernel
# features are derived from Cargo.toml, never listed by hand, so a profile can
# name nothing the kernel does not have, and what a profile takes out is taken
# out of the binary, not switched off at run time.
#
# The boot menu Standard, Hardened, Safe, Air-Gapped and Recovery choices are
# a different thing: a run-time posture any image offers. The build profiles
# decide what the image can ever do; the boot menu narrows it further.
{ lib, root }:
let
  kernelFeatures = (builtins.fromTOML (builtins.readFile (root + "/Cargo.toml"))).features;

  # Every feature a list of features turns on, by Cargo.toml.
  closure =
    fs:
    let
      step = acc: f:
        if builtins.elem f acc || !(kernelFeatures ? ${f}) then acc
        else builtins.foldl' step (acc ++ [ f ]) kernelFeatures.${f};
    in
    builtins.foldl' step [ ] fs;

  # A feature list with some features taken out of everything it turns on: a
  # feature that would bring one in is replaced by its own members, recursively,
  # and the unwanted ones are dropped.
  without =
    drop: fs:
    lib.concatMap (
      f:
      if builtins.elem f drop then [ ]
      else if lib.any (d: builtins.elem d (closure [ f ])) drop then without drop kernelFeatures.${f}
      else [ f ]
    ) fs;

  # Features the code tests of the kernel by name (cfg(feature = "...")), so they
  # can only be on as themselves, never replaced by their members.
  markers = [ "microkernel-setup-wizard" "microkernel-input-probe" "nonos-server" ];

  # First-boot setup is the only thing that ever records the choice to keep
  # anything (policy field Persistent), and with the installer it is what lets
  # an image write itself to a disk.
  installFeatures = [ "microkernel-setup-wizard" "nonos-capsule-setup-wizard" "nonos-capsule-install" "nonos-capsule-install-cli" ];

  # Everything that reaches a network: the drivers, the stack, and the
  # programs whose only job is to go online.
  networkFeatures = [
    "nonos-capsule-driver-virtio-net" "nonos-capsule-driver-e1000" "nonos-capsule-driver-rtl8139"
    "nonos-capsule-driver-rtl8169" "nonos-capsule-driver-iwlwifi" "nonos-capsule-driver-rtl8821ce"
    "nonos-capsule-driver-rtl8822ce"
    "nonos-capsule-driver-pcnet" "nonos-capsule-driver-vmxnet3" "nonos-capsule-driver-tulip"
    "nonos-capsule-driver-igb" "nonos-capsule-driver-ixgbe" "nonos-capsule-driver-e1000e"
    "nonos-capsule-driver-igc" "nonos-capsule-driver-netvsc"
    "nonos-capsule-driver-cdc-ecm" "nonos-capsule-driver-cdc-ncm" "nonos-capsule-driver-rndis"
    "nonos-capsule-driver-ax88179"
    "nonos-capsule-driver-rtl8153"
    "nonos-capsule-driver-mt7921"
    "nonos-capsule-driver-rtl8852be"
    "nonos-capsule-net-l2" "nonos-capsule-net-ip" "nonos-capsule-net-udp" "nonos-capsule-net-dhcp"
    "nonos-capsule-net-tcp" "nonos-capsule-net-dns" "nonos-capsule-net-ntp" "nonos-capsule-net-core"
    "nonos-capsule-net-sockets" "nonos-capsule-net-nym" "nonos-capsule-net-anon" "nonos-capsule-socks5"
    "nonos-capsule-browser" "nonos-capsule-app-store" "nonos-capsule-market" "nonos-capsule-installer"
    "nonos-capsule-model-fetch" "nonos-capsule-shield" "nonos-capsule-nox-settle" "nonos-capsule-prove-fetch"
  ];

  # The radios that are not a network: The LE host of Bluetooth, which pairs
  # keyboards and mice and so listens on the air. Hardened and Air-Gapped
  # take it out, as Air-Gapped takes out every network driver.
  radioFeatures = [ "nonos-capsule-driver-bt-usb" ];

  # Lets service capsules write to the serial console, which a hardened image must
  # not (Cargo.toml says why), and proof_io, whose one output is a line there.
  debugFeatures = [ "capsule-serial-debug" "nonos-capsule-proof-io" ];

  # Kernel features for tests alone: they inject input, trace to the serial
  # line or run a self-test from the kernel. No release resolve carries one,
  # and src/profile_guards.rs refuses the same list beside nonos-release
  # (NKA-2026-146).
  testOnlyFeatures = [ "input-probe-inject" "dbg-ring" "heap-track" "nonos-user-entry-proof"
    "nonos-capsule-input-probe" "nonos-tool-selftest" "nonos-staged-load" "nonos-capsule-stage-reaper" ];

  # Lets a machine with no IOMMU in service boot with its devices unconfined,
  # said everywhere; a hardened image must refuse those claims instead.
  # Would let a boot share an isolation group between two vendor drivers when
  # only a port without ACS joins them. Traffic between the two devices never
  # reaches the IOMMU, so one could read and write the registers of the other and
  # rings: no release image carries it, and the second claim is refused.
  sharedGroupFeatures = [ "nonos-shared-group-posture" ];
  postureFeatures = [ "nonos-dma-unconfined-posture" ] ++ sharedGroupFeatures;

  # Keeps the console lines of the kernel in memory for the Terminal `log`
  # (src/sys/serial/tail.rs); a hardened image keeps nothing.
  tailFeatures = [ "nonos-log-tail" ];

  # The payment path of the marketplace, for development images only: the meter, which no release seal has re-signed since its caps were
  # narrowed, and settle beside it. A release image gets the meter only when
  # the project names its profile and seals it; settle is already in
  # microkernel-full-gui by the choice of the project.
  marketDevFeatures = [ "nonos-capsule-payment" "nonos-capsule-nox-settle" ];

  # The policies of the bootloader, weakest first. Development compiles in the F12
  # override and is never sealed for release.
  loaders = [ "dev-qemu" "standard-qemu" "standard" "production" ];
  level = l: lib.lists.findFirstIndex (x: x == l) (throw "nonos.toml: loader \"${l}\" is not one of ${toString loaders}") loaders;

  profiles = {
    standard = {
      about = "the desktop for real hardware: the drivers of microkernel-full-gui, first-boot setup, the installer and the nsh/1 host";
      for = "a person's own machine, every day";
      privacy = "amnesic until the person chooses to install; only a program granted the network capability can open a socket, and the Nym mixnet client is there for those that use it; no capsule can write to the serial console (a development image can); the kernel keeps its own console lines in memory for the Terminal's log; nsh.front listens on TCP 2222 only while the route is Direct, never through Nym or Tor, and serves no one on a machine with no TPM or no enrolment";
      kernel = [ "microkernel-full-gui" "nonos-server" ];
      loader = "standard";
      drop = debugFeatures ++ sharedGroupFeatures;
    };
    server = {
      about = "the standard system with the nsh/1 host: nsh.front serves attested logins on TCP 2222 over the Direct route, and nsh.attest holds the host keys the machine makes at its first boot, sealed to its TPM";
      for = "a machine with a TPM that its operator logs in to over nsh";
      privacy = "standard, and nsh.front listens on TCP 2222 while the route is Direct, never through Nym or Tor; it admits only the users the machine's own role table grants, once the client has checked the machine's attestation; with no TPM it serves no one";
      kernel = [ "microkernel-full-gui" "nonos-server" ];
      loader = "standard";
      drop = debugFeatures ++ sharedGroupFeatures;
    };
    hardened = {
      about = "the standard system with Secure Boot and a TPM required at boot and no serial console for capsules";
      for = "a machine that may be seized or tampered with";
      privacy = "standard, and the loader refuses to start without Secure Boot and a TPM to measure into; no capsule can write to a console anyone could read, and the kernel keeps none of its console lines in memory; no Bluetooth";
      kernel = [ "microkernel-full-gui" ];
      loader = "production";
      drop = debugFeatures ++ postureFeatures ++ tailFeatures ++ radioFeatures;
    };
    airgapped = {
      about = "hardened, with no network driver, stack or online program compiled in; installs only from offline media";
      for = "keys and documents that must never touch a network";
      privacy = "hardened, and no code that could reach a network exists in the image: no driver, no stack, no program that goes online, no Bluetooth";
      kernel = [ "microkernel-full-gui" ];
      loader = "production";
      drop = debugFeatures ++ postureFeatures ++ tailFeatures ++ networkFeatures ++ radioFeatures;
    };
    qemu = {
      about = "the desktop for virtual machines, without the drivers only real hardware has";
      for = "trying NONOS in a virtual machine, and CI's boot smoke; not an image to install on a computer";
      privacy = "the standard posture, inside a virtual machine whose host sees everything";
      kernel = [ "microkernel-desktop-gui" "microkernel-setup-wizard" ];
      loader = "standard-qemu";
      drop = [ ];
    };
    dev = {
      about = "the qemu image with the loader's development policy and path-only attestation; the seal refuses it for release";
      for = "working on NONOS itself";
      privacy = "none promised: the loader's development override is compiled in, and the gates admit capsules on their path alone, without the STARK proof";
      kernel = [ "microkernel-desktop-gui" "microkernel-setup-wizard" "nonos-dev-attest" "nonos-capsule-drives" ];
      loader = "dev-qemu";
      drop = [ ];
    };
    selftest = {
      about = "the dev image with the attack suite's capsule, which tries what an attacker would at boot";
      for = "the self-test: tools/nonos-selftest boots it and judges every refusal";
      privacy = "none promised, as dev; the kernel's warnings also go to the serial line";
      # No first-boot setup: the desktop comes up at once, so the shell the
      # attack capsule deputy-escape asks is serving when it runs.
      kernel = [ "microkernel-desktop-gui" "nonos-dev-attest" "nonos-capsule-attack" "nonos-capsule-nox-settle" ];
      loader = "dev-qemu";
      drop = [ ];
    };
    gauntlet = {
      about = "the dev image without first-boot setup, so its apps start at boot: a Gauntlet job's headless Terminal runs one agent in a box, writes the report to serial and exits";
      for = "tools/agentproof-gauntlet: an agent run in CI, its build failed on any refusal";
      privacy = "none promised, as dev; the box's report and the program's output go to the serial line";
      kernel = [ "microkernel-desktop-gui" "nonos-dev-attest" "nonos-agentproof" ];
      loader = "dev-qemu";
      drop = [ ];
    };
    lab = {
      about = "the dev image with net.raw and the lab card it sends and captures on: raw sockets on a separate lab segment";
      for = "reproducing scans and protocol faults against hosts on a lab network, never the person's own";
      privacy = "none promised, as dev; a program holding RawNetInject sends hand-built packets on the lab card and one holding RawNetCapture reads every frame that card hears, with the band's raw network mark lit while it does; the person's own card stays the stack's alone and net.raw cannot reach it";
      # The capsule of the attack suite too: holding neither raw bit, it asks
      # net.raw for raw sockets and must be refused (attack suite, lab boot).
      kernel = [ "microkernel-desktop-gui" "nonos-dev-attest" "nonos-capsule-net-raw" "nonos-capsule-lab-probe" "nonos-capsule-attack" ];
      loader = "dev-qemu";
      drop = [ ];
      # The lab nonos-qemu --lab gives it (tools/nonos_qemu/machine.py): the
      # card at 00:10.0, its address from the DHCP of that network, and the network.
      # nonos.toml [lab] names another.
      lab = { nic = "00:10.0"; addr = "10.9.0.15"; nets = "10.9.0.0/24"; };
    };
    city = {
      about = "the dev image with the City, the agents' work drawn as a city from the NEVL log";
      for = "the City's gate: the capsule on a booted image";
      privacy = "none promised, as dev; the city's log stays on the machine";
      # No first-boot setup, as selftest: the City starts at boot.
      kernel = [ "microkernel-desktop-gui" "nonos-dev-attest" "nonos-capsule-city" "nonos-capsule-linux-box" ];
      loader = "dev-qemu";
      drop = [ ];
    };
    records = {
      about = "the standard image's development twin with the platform-records probe, which takes the loopback, virtio-net and storage figures at boot";
      for = "tools/nonos-records: the figures docs/platform/records.md holds NONOS to, on a booted image";
      privacy = "none promised, as dev; the probe writes one file to the data volume, removes it, and prints its figures on the serial line";
      # The standard kernel as its development twin resolves it (path-only
      # attestation, capsule serial output for the probe lines), and the
      # probe, and the launch trace, whose exit line times the terminal
      # `linux true` from spawn to exit: nothing else, so no record comes from
      # a tuned build.
      kernel = [ "microkernel-full-gui" "nonos-server" "nonos-dev-attest" "nonos-capsule-records" "nonos-launch-trace" ];
      loader = "dev-qemu";
      drop = sharedGroupFeatures;
    };
    nox = {
      about = "the dev image with the NOX probe, which asks nox_settle to read each contract of the NOX set on the local chain at boot";
      for = "booted-image evidence of the NOX rows: the pins of the set read on the local test chain of the boot lane";
      privacy = "none promised, as dev; the probe reaches only nox_settle, nox_settle only the local chain of the lane, and the results go to the serial line";
      # No first-boot setup, as city: the probe starts at boot.
      kernel = [ "microkernel-desktop-gui" "nonos-dev-attest" "nonos-capsule-nox-probe" ];
      loader = "dev-qemu";
      drop = [ ];
    };
    recon-lab = {
      about = "the dev image that runs the recon probe once at boot against a lab server on the QEMU host, with the lab scope a development vfs seeds";
      for = "ci-recon-lab: the probe's whole path in a booted image, scope, signature, audit and one HTTP request to 10.0.2.2:18082";
      privacy = "none promised, as dev; the lab trust root is a test key, the scope names the QEMU host alone, and the probe's result goes to the serial line";
      # No first-boot setup, as selftest: init runs the probe once vfs and
      # the network are up, with no one at the desktop.
      kernel = [ "microkernel-desktop-gui" "nonos-dev-attest" "nonos-recon-probe-lab" ];
      loader = "dev-qemu";
      drop = [ ];
    };
    core = {
      about = "the microkernel and its base capsules, no desktop";
      for = "kernel work and the smallest image that boots";
      privacy = "amnesic; no network and no desktop, so nothing to install or keep";
      kernel = [ "microkernel-capsules" ];
      loader = "standard-qemu";
      drop = debugFeatures;
    };
  };

  defaults = {
    profile = "standard";
    # A development twin of the profile: its kernel features unchanged, with
    # path-only attestation and the development policy of the loader, so a test
    # image is enrolled in seconds. Named <profile>-dev and never sealed for
    # release.
    dev = false;
    smp = true;
    install = true;
    rollback_index = 1;
    features = [ ];
    # A the lab of lab build (profile lab): the PCI location of the lab card, its own
    # address and the networks net.raw may send to. Empty in any other build.
    lab = { nic = ""; addr = ""; nets = ""; };
    # The NONOS package mirror the in-tree tools install from; empty, none.
    linux_packages = ""; linux_sources = ""; # and where source recipes' content is
    # The Debian archive Debian-family listings install from; empty, none.
    linux_debian = "";
    # go_tests = "K/N": batch K of N of the tests of the Go standard library, for
    # the go_tests capsule; development images only (tools/nonos_seal/go_tests.py).
    # std_tests = true: the upstream std suite in the store, for spawn_proof
    # to start; development images only (userland/capsule_std_tests/run.sh).
    # wasm_spec = true: the wasm spec tests, wasm and the suite, likewise
    # (userland/capsule_wasm_spec/run.sh).
    # go_std = 3, "5-10" or [5, 6]: the go-std batches of a development
    # image (go-std.nix, tools/nonos_seal/go_std.py).
    store = { linux = true; media = true; cpython_tests = false; std_tests = false; wasm_spec = false; go_tests = ""; go_std = 1; };
  };

  resolve =
    raw:
    let
      profile = raw.profile or defaults.profile;
      p = profiles.${profile} or (throw "nonos.toml: profile \"${profile}\" is not one of ${toString (builtins.attrNames profiles)}");
      # A profile that names its lab (lab) starts from it; nonos.toml may name another.
      c = lib.recursiveUpdate (defaults // lib.optionalAttrs (p ? lab) { inherit (p) lab; }) raw;
      unknown = lib.subtractLists (builtins.attrNames defaults ++ [ "loader" ]) (builtins.attrNames raw);
      # A [store] key no reader knows would leave its group as it was, unsaid;
      # libcxx_test is read where the capsules are built (default.nix).
      unknownStore = lib.subtractLists (builtins.attrNames defaults.store ++ [ "libcxx_test" ])
        (builtins.attrNames (raw.store or { }));
      loader = if c.dev then "dev-qemu" else raw.loader or p.loader;
      # A development twin keeps the capsule serial output its profile kernel
      # has, whatever the profile takes out (docs/build/profiles.md): bring-up
      # reads the drivers' lines. It adds none a kernel never had (core).
      drop = (if c.dev then lib.subtractLists debugFeatures p.drop else p.drop)
        ++ lib.optionals (!c.install) installFeatures;
      listed = p.kernel ++ lib.optional c.smp "nonos-smp" ++ c.features
        ++ lib.optional (c.dev && !(builtins.elem "nonos-dev-attest" p.kernel)) "nonos-dev-attest"
        ++ lib.optionals (loader == "dev-qemu") marketDevFeatures
        # A release kernel checks the boot aggregate under a root its trust
        # anchor signed (docs/security/boot-aggregate.md); the seal installs it.
        ++ lib.optionals (loader != "dev-qemu") [ "nonos-release" "nonos-boot-aggregate" ];
      # A kernel that admits capsules on their path alone says so with the
      # the marker of development twin; beside nonos-production it does not compile
      # without it (src/lib.rs).
      features = without drop (listed
        ++ lib.optional (builtins.elem "nonos-dev-attest" listed) "nonos-dev-twin");
      enabled = closure features;
      missing = builtins.filter (f: !(kernelFeatures ? ${f})) features;
      leaked = builtins.filter (f: builtins.elem f enabled) drop;
      base = p.kernel ++ lib.optional c.smp "nonos-smp" ++ c.features;
      # A marker the profile needs, whose members bring in something the
      # profile takes out, cannot be kept: the Cargo.toml of the kernel has to stop
      # tying the two together first.
      tangled = builtins.filter (m: !(builtins.elem m drop) && builtins.elem m (closure base)
        && lib.any (d: builtins.elem d (closure [ m ])) drop) markers;
    in
    assert lib.assertMsg (unknown == [ ]) "nonos.toml: unknown keys ${toString unknown}";
    assert lib.assertMsg (unknownStore == [ ]) "nonos.toml: unknown [store] keys ${toString unknownStore}";
    assert lib.assertMsg (missing == [ ]) "nonos.toml: Cargo.toml has no feature ${toString missing}";
    assert lib.assertMsg (leaked == [ ]) "nonos.toml: profile ${c.profile} cannot carry ${toString leaked}";
    assert lib.assertMsg (c.dev || level loader >= level p.loader) "nonos.toml: profile ${c.profile} needs at least loader ${p.loader}, not ${loader}";
    assert lib.assertMsg (!(builtins.elem "nonos-release" features) || !(lib.any (f: builtins.elem f enabled) testOnlyFeatures))
      "nonos.toml: a release build of profile ${c.profile} cannot carry ${toString (builtins.filter (f: builtins.elem f enabled) testOnlyFeatures)}";
    # Capsule lines on the serial console leak what a shipped image does: no
    # image a release loader (standard, production) boots may carry them.
    assert lib.assertMsg (!(lib.any (f: builtins.elem f enabled) debugFeatures) || level loader < level "standard")
      "nonos.toml: profile ${c.profile} with loader ${loader} cannot carry ${toString debugFeatures}";
    # Two devices behind a port without ACS reach each other registers
    # without passing the IOMMU: no image a real-hardware loader (standard,
    # production) boots may let two drivers hold such a pair.
    assert lib.assertMsg (!(lib.any (f: builtins.elem f enabled) sharedGroupFeatures) || level loader < level "standard")
      "nonos.toml: profile ${c.profile} with loader ${loader} cannot carry ${toString sharedGroupFeatures}";
    assert lib.assertMsg (builtins.isBool c.dev) "nonos.toml: dev is true or false";
    assert lib.assertMsg (builtins.isInt c.rollback_index && c.rollback_index >= 1) "nonos.toml: rollback_index is an integer from 1";
    assert lib.assertMsg (builtins.isString c.linux_packages && builtins.match "[A-Za-z0-9.-]*(:[0-9]+)?" c.linux_packages != null)
      "nonos.toml: linux_packages is name:port, or empty";
    assert lib.assertMsg (builtins.isString c.linux_debian && builtins.match "[A-Za-z0-9.-]*(:[0-9]+)?" c.linux_debian != null)
      "nonos.toml: linux_debian is name:port, or empty";
    # Path-only attestation belongs to the development loader, whose loader
    # takes the same path-only kernel trailer; no other image may carry it.
    assert lib.assertMsg (!(builtins.elem "nonos-dev-attest" enabled) || loader == "dev-qemu")
      "nonos.toml: nonos-dev-attest admits capsules without their STARK proof and needs loader dev-qemu";
    # Test 5 proves the pinned wallet vectors at boot: a development test,
    # never in an image any other loader boots.
    assert lib.assertMsg (!(builtins.elem "nonos-capsule-shield-vectors" enabled) || loader == "dev-qemu")
      "nonos.toml: nonos-capsule-shield-vectors is Test 5, for development images only (dev = true)";
    # The capsule of the attack suite tries what an attacker would: a development
    # test, never in an image any other loader boots.
    assert lib.assertMsg (!(builtins.elem "nonos-capsule-attack" enabled) || loader == "dev-qemu")
      "nonos.toml: nonos-capsule-attack is the attack suite, for development images only (profile selftest)";
    # The Go port proof and the Go standard library test runner run
    # development programs with Network, FileSystem and ProcessSpawn: never
    # in an image any other loader boots. The children of the runner open real
    # listeners and write real files, so it stays out of the attack suite
    # image too, where a test could perturb the boot the suite judges.
    assert lib.assertMsg (!(lib.any (f: builtins.elem f enabled) [ "nonos-capsule-go-proof" "nonos-capsule-go-tests" ])
      || loader == "dev-qemu")
      "nonos.toml: nonos-capsule-go-proof and nonos-capsule-go-tests are for development images only (dev = true)";
    # wasm is a development tool until the release signer seals it.
    assert lib.assertMsg (!(builtins.elem "nonos-capsule-wasm" enabled) || loader == "dev-qemu")
      "nonos.toml: nonos-capsule-wasm is for development images only (dev = true)";
    # test262, the JavaScript conformance runner, is a development tool alone.
    assert lib.assertMsg (!(builtins.elem "nonos-capsule-test262" enabled) || loader == "dev-qemu")
      "nonos.toml: nonos-capsule-test262 is for development images only (dev = true)";

    # The language test tools (the libc++ tests, the Zig std checks and suite,
    # Lua, Ruby, Perl, PHP, OCaml, the Java runtime, Erlang/OTP, clang with
    # ld.lld, rustc with cargo, the go tool, the Go standard library, GHC, Elixir, R and Embedded Swift) and
    # the agent (userland/tool_agent) are development tools, signed by a development seal alone.
    assert lib.all (f: lib.assertMsg (!(builtins.elem f enabled) || loader == "dev-qemu")
      "nonos.toml: ${f} is for development images only (dev = true)") [
      "nonos-capsule-libcxx-test" "nonos-capsule-zig-test" "nonos-capsule-zig-std" "nonos-capsule-lua-test"
      "nonos-capsule-ruby-test" "nonos-capsule-perl-test" "nonos-capsule-php-test" "nonos-capsule-ocaml-test"
      "nonos-capsule-java-test" "nonos-capsule-erlang-test"
      "nonos-capsule-cc-test" "nonos-capsule-rustc-test" "nonos-capsule-go-test"
      "nonos-capsule-go-std" "nonos-capsule-haskell-test" "nonos-capsule-elixir-test" "nonos-capsule-r-test"
      "nonos-capsule-swift-embedded-test" "nonos-capsule-agent" ];
    assert lib.assertMsg (!(builtins.elem "nonos-capsule-go-tests" enabled && builtins.elem "nonos-capsule-attack" enabled))
      "nonos.toml: nonos-capsule-go-tests stays out of the attack suite's image (profile selftest)";
    # A tool a Terminal starts is started by the person at it: a Terminal of
    # capsules.json that runs a line no person typed (the Gauntlet copy of
    # tools/agentproof_gauntlet/image.py, agentproof-headless, or
    # nonos-autorun-selftest) is never built beside clang or rustc
    # (adr/0006-clang-lld-image-bound-plan-hold.md, scripts/check_tool_terminal.py).
    assert lib.assertMsg (!(lib.any (e: e.slug == "terminal"
        && lib.any (f: lib.hasInfix f (e.cargo_features or "")) [ "agentproof-headless" "nonos-autorun-selftest" ])
        (builtins.fromJSON (builtins.readFile (root + "/tools/nix/capsules.json")))
      && lib.any (f: builtins.elem f enabled) [ "nonos-capsule-cc-test" "nonos-capsule-rustc-test" "nonos-capsule-go-test" ]))
      "nonos.toml: a scripted Terminal (agentproof-headless, nonos-autorun-selftest) is never built with nonos-capsule-cc-test, nonos-capsule-rustc-test or nonos-capsule-go-test";
    # The sealed manifest of the meter is stale and no release profile names it:
    # until the project does, only the development loader carries it.
    assert lib.assertMsg (!(builtins.elem "nonos-capsule-payment" enabled) || loader == "dev-qemu")
      "nonos.toml: nonos-capsule-payment, the meter, is for development images only until the project seals it into a release profile";
    # nsh.front listens on TCP 2222: the nsh capsules ship in the server
    # profile (nonos-server) and in development images, never in a desktop
    # release image (src/lib.rs refuses them there too).
    assert lib.assertMsg (!(lib.any (f: builtins.elem f enabled) [ "nonos-capsule-nsh-attest" "nonos-capsule-nsh-front" ])
      || builtins.elem "nonos-server" enabled || loader == "dev-qemu")
      "nonos.toml: the nsh capsules ship in profile server (nonos-server), or in a development image (dev = true)";
    # Raw network access, and the lab it runs on, belong to a development
    # image alone; a lab kernel needs its lab named, and no other names one.
    assert lib.assertMsg (!(builtins.elem "nonos-lab-raw-net" enabled) || loader == "dev-qemu")
      "nonos.toml: nonos-lab-raw-net gives a capsule raw network access and is for development images only (profile lab)";
    assert lib.assertMsg (builtins.elem "nonos-lab-raw-net" enabled == (c.lab.nic != "" && c.lab.addr != "" && c.lab.nets != ""))
      "nonos.toml: a lab build names [lab] nic, addr and nets; no other build names them";
    c // {
      inherit features enabled loader;
      # What the profile takes out, closed over Cargo.toml: none of it may be
      # in the kernel, and the receipt checks the bytes of the kernel for it.
      taken_out = lib.unique (lib.concatMap (d: closure [ d ]) drop);
      blocked =
        if tangled == [ ] then null
        else "profile ${c.profile} takes out ${toString (builtins.filter (d: lib.any (m: builtins.elem d (closure [ m ])) tangled) drop)}, "
          + "and Cargo.toml's ${toString tangled} brings it back in; until the kernel's features separate the two, "
          + "this profile builds only with install = false";
      inherit (p) about for privacy;
      name = c.profile + lib.optionalString (c.dev && c.profile != "dev") "-dev" + lib.optionalString (!c.install) "-live";
      release = loader != "dev-qemu";
      network = lib.any (f: builtins.elem f enabled) networkFeatures;
      installer = builtins.all (f: builtins.elem f enabled) [ "microkernel-setup-wizard" "nonos-capsule-install" ];
    };
in
{
  inherit profiles resolve closure testOnlyFeatures;

  # What `make profiles` prints: each profile, what it is for, and what it
  # promises about privacy, from the definitions above.
  describe = lib.concatStrings (lib.mapAttrsToList (n: p: ''
    ${n}
      ${p.about}
      for:     ${p.for}
      privacy: ${p.privacy}
      loader:  ${p.loader}

  '') profiles);
  file = builtins.fromTOML (builtins.readFile (root + "/nonos.toml"));
}
