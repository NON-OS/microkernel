# No release capsule carries the local test chain's names (P5). Every capsule
# a release image takes (capsules.nix, bySlug) is searched for the RPC name,
# which only a development build compiles in, and for the throwaway TLS root
# a development nonos_tls trusts (tools/devnet/tls): its subject's name and
# its key's SHA-256, the pin src/roots/dev.rs compiles in, read through od so
# a newline byte in it cannot split the search. Every capsule with a
# development twin (dev_cargo_features) is also searched for the address that
# name is dialled at. Another capsule may hold that address for its own
# reasons: tokio-smoke dials QEMU's host by default. The carriers' development
# twins must hold all of them, so a search that stopped finding them fails,
# not passes. scripts/check_devnet_feature.py lets this file name them, and
# only them. The std proof's throwaway chain (tools/std-tls) is held to the
# same rule: no release capsule carries its names or its root's key, and a
# development spawn_proof built with the chain must.
{ pkgs, lib, capsules }:
let
  names = [
    "rpc.devnet.nonos.test"
    "NONOS-devnet-throwaway-root"
  ];
  twinNames = [
    "10.0.2.2"
  ];
  # sha256 of tools/devnet/tls/root_spki.der; a stale value fails the carriers.
  pin = "fca7184fe002e4d959866cfbb8e273f3960031924457fcfdb10544b7f7a4a12d";
  # The development capsules that dial the local chain's RPC.
  carriers = [ "nox-settle" ];
  # The std proof's own throwaway chain (tools/std-tls), which the
  # development spawn_proof alone compiles in (its std-tls-chain feature): the
  # leaf's name, the root's name, and the root's public key, the 65 bytes of
  # its P-256 point, which the embedded root.der holds as they are.
  stdNames = [
    "tls-proof.std.nonos.test"
    "NONOS-std-tls-proof-throwaway-root"
  ];
  stdKey = "043626538b1aa2859f1825870bd5a270461d8148f9b6cb662a53d7c786166b527b3e6e2cdcef08793cc4dcc1dfb60ae39d3f4d9ababbf2045ae3b1bb0aa92eabbf";
  stdCarriers = [ "spawn-proof" ];
  # The chain's root is not in the tree: generate.py writes it on the machine
  # that runs the check, and no flake build turns std-tls-chain on. A carrier
  # must hold the chain only once its development build differs from its
  # release one, so the search for it starts when a build does.
  stdTwins = builtins.filter (slug: capsules.bySlugDev.${slug}.drvPath != capsules.bySlug.${slug}.drvPath) stdCarriers;
  hexBytes = hex: lib.concatMapStrings (i: " ${builtins.substring (i * 2) 2 hex}") (lib.range 0 (builtins.stringLength hex / 2 - 1));
  pinBytes = hexBytes pin;
  stdKeyBytes = hexBytes stdKey;
  # A twin: a capsule bySlugDev builds again, so its two drvs differ. The std
  # chain's carriers are twins for that chain alone: spawn_proof's release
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
  presentStd =
    slug:
    lib.concatMapStrings (f: ''
      ${f.test} || { echo "development ${slug} lacks ${f.what}: the search finds nothing" >&2; exit 1; }
    '') (map (name: { test = holds name "${capsules.bySlugDev.${slug}}/*"; what = name; }) stdNames
      ++ [ { test = holdsStdKey "${capsules.bySlugDev.${slug}}/*"; what = "the std root's key"; } ]);
in
pkgs.runCommand "release-names" { } ''
  ${lib.concatMapStrings (n: absent (holds n) n capsules.catalogue) names}
  ${absent holdsPin "the throwaway root's pin" capsules.catalogue}
  ${lib.concatMapStrings (n: absent (holds n) n twins) twinNames}
  ${lib.concatMapStrings present carriers}
  ${lib.concatMapStrings (n: absent (holds n) n capsules.catalogue) stdNames}
  ${absent holdsStdKey "the std throwaway root's key" capsules.catalogue}
  ${lib.concatMapStrings presentStd stdTwins}
  touch $out
''
