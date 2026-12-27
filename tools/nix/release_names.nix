# No release capsule carries the names of the local test chain (P5). Every capsule
# a release image takes (capsules.nix, bySlug) is searched for the RPC name,
# which only a development build compiles in, and for the throwaway TLS root
# a development nonos_tls trusts (tools/devnet/tls): the name of its subject and
# the SHA-256 of its key, the pin src/roots/dev.rs compiles in, read through od so
# a newline byte in it cannot split the search. Every capsule with a
# development twin (dev_cargo_features) is also searched for the address that
# name is dialled at. Another capsule may hold that address for its own
# reasons: tokio-smoke dials the host of QEMU by default. The carriers' development
# twins must hold all of them, so a search that stopped finding them fails,
# not passes. scripts/check_devnet_feature.py lets this file name them, and
# only them. The throwaway chain of the std proof (tools/std-tls) is held to the
# same rule: no release capsule carries its names or the key of its root, and a
# development spawn_proof built with the chain must.
{ pkgs, lib, capsules }:
let
  names = [
    "rpc.devnet.nonos.test"
    "NONOS-devnet-throwaway-root"
  ];
  twinNames = [
    "10.0.2.100"
  ];
  # sha256 of tools/devnet/tls/root_spki.der; a stale value fails the carriers.
  pin = "fca7184fe002e4d959866cfbb8e273f3960031924457fcfdb10544b7f7a4a12d";
  # The development capsules that dial the RPC of the local chain.
  carriers = [ "nox-settle" "wallet-nonos" ];
  # The network the development wallet lists for that chain, by name alone
  # (its dev-chain build): no release capsule carries the name, and the
  # development wallet must.
  walletNames = [ "Local dev chain" ];
  walletCarriers = [ "wallet-nonos" ];
  # The older Shield pool on Sepolia (nonos_nox_config SEPOLIA_SHIELD) and its
  # landers: no release capsule carries them, the development ones must.
  olderPool = [ "0xaEe51E82965Ec1DeD870F3f4c248Ad4AdDc3e1cb" ];
  olderPoolCarriers = [ "shield" "wallet-nonos" ];
  landers = [
    "mforujillfk4w5h2zqgxdzendn3qb2zes4r2h57ownojshhmtcdzgdyd.onion"
    "lfpw5uoslfiqmwsc7o2d2qts3grmfnixrhae3hkgkv6x4dlxpvafp4yd.onion"
    "7ywwruseitmycfjwh2upbecetm6edej7pkxpp4xtzmtioes4ubs63kad.onion"
    "g7uyxmffgim7sneprrkdp4ecshupvd3kuaadho6f7e2gcd3gazimriyd.onion"
    "ewjq3ue43pclh6qyx3triup7org64nykbjgy7tmderlzzx27kstfdiqd.onion"
  ];
  landerCarriers = [ "shield" ];
  # The throwaway chain of the std proof (tools/std-tls), which the
  # development spawn_proof alone compiles in (its std-tls-chain feature): the
  # the name of the leaf, the root name, and the public key of the root, the 65 bytes of
  # its P-256 point, which the embedded root.der holds as they are.
  stdNames = [
    "tls-proof.std.nonos.test"
    "NONOS-std-tls-proof-throwaway-root"
  ];
  stdKey = "043626538b1aa2859f1825870bd5a270461d8148f9b6cb662a53d7c786166b527b3e6e2cdcef08793cc4dcc1dfb60ae39d3f4d9ababbf2045ae3b1bb0aa92eabbf";
  stdCarriers = [ "spawn-proof" ];
  # The root of the chain is not in the tree: generate.py writes it on the machine
  # that runs the check, and no flake build turns std-tls-chain on. A carrier
  # must hold the chain only once its development build differs from its
  # release one, so the search for it starts when a build does.
  stdTwins = builtins.filter (slug: capsules.bySlugDev.${slug}.drvPath != capsules.bySlug.${slug}.drvPath) stdCarriers;
  hexBytes = hex: lib.concatMapStrings (i: " ${builtins.substring (i * 2) 2 hex}") (lib.range 0 (builtins.stringLength hex / 2 - 1));
  pinBytes = hexBytes pin;
  stdKeyBytes = hexBytes stdKey;
  # A twin: a capsule bySlugDev builds again, so its two drvs differ. The std
  # the carriers of the chain are twins for that chain alone: spawn_proof release
  # build reaches the host at the address for its socket checks.
  twins = builtins.filter (e: capsules.bySlugDev.${e.slug}.drvPath != capsules.bySlug.${e.slug}.drvPath
    && !(lib.elem e.slug stdCarriers)) capsules.catalogue;
  elf = set: e: "${set.${e.slug}}/${e.bin}";
  holds = name: file: "grep -qaF ${lib.escapeShellArg name} ${file}";
  holdsHex = bytes: file: "od -An -v -tx1 ${file} | tr -d '\\n' | grep -qF ${lib.escapeShellArg bytes}";
  holdsPin = holdsHex pinBytes;
  holdsStdKey = holdsHex stdKeyBytes;
  absent =
    test: what: entries:
    lib.concatMapStrings (e: ''
      if ${test (elf capsules.bySlug e)}; then
        echo "release capsule ${e.slug} carries ${what}" >&2; exit 1
      fi
    '') entries;
  present =
    slug:
    lib.concatMapStrings (f: ''
      ${f.test} || { echo "development ${slug} lacks ${f.what}: the search finds nothing" >&2; exit 1; }
    '') (map (name: { test = holds name "${capsules.bySlugDev.${slug}}/*"; what = name; }) (names ++ twinNames)
      ++ [ { test = holdsPin "${capsules.bySlugDev.${slug}}/*"; what = "the root's pin"; } ]);
  presentNames =
    wanted: slug:
    lib.concatMapStrings (name: ''
      ${holds name "${capsules.bySlugDev.${slug}}/*"} || { echo "development ${slug} lacks ${name}: the search finds nothing" >&2; exit 1; }
    '') wanted;
  presentStd =
    slug:
    lib.concatMapStrings (f: ''
      ${f.test} || { echo "development ${slug} lacks ${f.what}: the search finds nothing" >&2; exit 1; }
    '') (map (name: { test = holds name "${capsules.bySlugDev.${slug}}/*"; what = name; }) stdNames
      ++ [ { test = holdsStdKey "${capsules.bySlugDev.${slug}}/*"; what = "the std root's key"; } ]);
  # Every search a release capsule is held to, over the capsules given.
  releaseScan = entries: ''
    ${lib.concatMapStrings (n: absent (holds n) n entries) names}
    ${absent holdsPin "the throwaway root's pin" entries}
    ${lib.concatMapStrings (n: absent (holds n) n entries) walletNames}
    ${lib.concatMapStrings (n: absent (holds n) n entries) (olderPool ++ landers)}
    ${lib.concatMapStrings (n: absent (holds n) n entries) stdNames}
    ${absent holdsStdKey "the std throwaway root's key" entries}
  '';
  # A capsule copied out of an upstream suite (target/upstream-*) is each a
  # long build of its own, the clang of cc-test alone near two hours. Searched
  # in one check, they all landed on one runner; each gets a check of its own,
  # release-names-<slug>, so the shards of CI build them side by side. The
  # searches are the same, and every catalogue capsule is in exactly one check.
  fromUpstream = e: builtins.match "target/upstream-[^/]+/.*" e.prebuilt != null;
  # The upstream builds that run programs of an x86_64 Linux build machine on
  # the way, so a Mac cannot make them; every Linux check still searches them.
  linuxBuilt = {
    perl-test = "miniperl and its host tools link a musl of the build machine, built on x86_64 alone (userland/nonos_lua/test/host-musl.sh)";
    erlang-test = "Erlang's host tools link the same musl of the build machine (userland/nonos_erlang/host.sh)";
    elixir-test = "Erlang's host tools link the same musl of the build machine (userland/nonos_lua/test/host-musl.sh)";
    haskell-test = "the boot GHC is a static x86_64 Linux program, and GHC merges objects with GNU ld (userland/nonos_haskell/prepare.sh)";
    java-test = "the boot JDK is a Linux build, run here with its loader set by autoPatchelf (tools/nix/java-test.nix)";
    rustc-test = "the Rust bootstrap builds for an x86_64-unknown-linux-gnu build machine (userland/nonos_rustc/build.sh)";
    ocaml-test = "the cross build compiles its own tools for the build machine with the target's -function-sections, which Mach-O has not";
    r-test = "R and its libraries configure the build machine as Linux (userland/nonos_r/build.sh, libs.sh)";
    swift-embedded-test = "the Swift standard library of a Mac carries Embedded Swift for Apple targets alone, with no x86_64-unknown-linux-gnu module or Unicode data tables (tools/nix/swift-embedded-test.nix)";
  };
  builtHere = e: pkgs.stdenv.hostPlatform.isLinux || !(linuxBuilt ? ${e.slug});
  apart = builtins.filter (e: fromUpstream e && builtHere e) capsules.catalogue;
  together = builtins.filter (e: !fromUpstream e) capsules.catalogue;
in
{
  release-names = pkgs.runCommand "release-names" { } ''
    ${releaseScan together}
    ${lib.concatMapStrings (n: absent (holds n) n twins) twinNames}
    ${lib.concatMapStrings present carriers}
    ${lib.concatMapStrings (presentNames walletNames) walletCarriers}
    ${lib.concatMapStrings (presentNames olderPool) olderPoolCarriers}
    ${lib.concatMapStrings (presentNames landers) landerCarriers}
    ${lib.concatMapStrings presentStd stdTwins}
    touch $out
  '';
}
// lib.listToAttrs (map (e: lib.nameValuePair "release-names-${e.slug}" (pkgs.runCommand "release-names-${e.slug}" { } ''
  ${releaseScan [ e ]}
  touch $out
'')) apart)
