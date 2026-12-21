# The host programs the seal and the checks run, built once for the build
# machine. Each is the same crate and lock the make rules build.
{ rustBuild, src }:
let
  hostTool =
    { name, dir, bins, args ? "" }:
    rustBuild {
      name = "nonos-host-${name}";
      src = src.crate dir [ ];
      lockFiles = [ (src.root + "/${dir}/Cargo.lock") ];
      script = ''
        cd ${dir}
        mkdir -p $out/bin
        cargo build --frozen --release ${args}
        for b in ${toString bins}; do cp target/release/$b $out/bin/; done
      '';
    };
in
{
  capsule-sign = hostTool { name = "capsule-sign"; dir = "nonos-sign"; bins = [ "capsule-sign" ]; args = "--bin capsule-sign"; };
  stark-enroll = hostTool { name = "stark-enroll"; dir = "nonos-stark-enroll"; bins = [ "nonos-stark-enroll" ]; };
  embed-trailer = hostTool { name = "embed-trailer"; dir = "nonos-bootloader/tools/embed-trailer"; bins = [ "embed-trailer" ]; };
  sign-kernel = hostTool { name = "sign-kernel"; dir = "nonos-bootloader/tools/sign-kernel"; bins = [ "sign-kernel" ]; };
  marketplace-index = hostTool { name = "marketplace-index"; dir = "nonos-mk"; bins = [ "marketplace-index" ]; args = "--bin marketplace-index"; };
  nonos-toolchain = hostTool { name = "nonos-toolchain"; dir = "tools/nonos_toolchain"; bins = [ "nonos_toolchain" ]; };
  nonos-pack = hostTool { name = "nonos-pack"; dir = "tools/nonos-pack"; bins = [ "nonos-pack" ]; args = "--bin nonos-pack"; };
  nonos-verify = hostTool { name = "nonos-verify"; dir = "nonos-verify"; bins = [ "nonos-verify" ]; };
  proof-verify = hostTool { name = "proof-verify"; dir = "nonos-proof-verify"; bins = [ "nonos-proof-verify" ]; };
}
