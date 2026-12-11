# A Linux KVM guest that runs llama.cpp: The other side of R4, on the same
# virtualisation as the NONOS guest it is compared with. The output holds
# bzImage, initrd and the QEMU the NONOS launcher runs (pkgs.qemu), which
# tools/nonos_tide_ladder/guest.py boots with the class memory and CPUs and
# the model GGUF parts as raw virtio disks, as the NONOS data disk is
# attached.
#
# llama.cpp is the commit tools/nix/sources.txt pins, built with every CPU
# variant of its CPU backend (GGML_CPU_ALL_VARIANTS): at start it loads the
# variant best for the CPU the guest sees (AVX-512, VNNI and AMX on a host
# that has them), so the build is the same on every builder.
#
# The init of the guest loads virtio_pci and virtio_blk, reads the job the host
# wrote to the first virtio disk (a shell script, padded with NUL bytes),
# runs it and powers off. The output of the job goes to the serial console.
{
  pkgs,
  lib,
  llama,
}:
let
  kernel = pkgs.linuxPackages.kernel;
  llamaCpp = pkgs.stdenv.mkDerivation {
    pname = "llama-cpp-guest";
    version = "00af63567a3";
    src = llama;
    nativeBuildInputs = [ pkgs.cmake ];
    cmakeFlags = [
      "-DCMAKE_BUILD_TYPE=Release"
      "-DBUILD_SHARED_LIBS=ON"
      "-DGGML_NATIVE=OFF"
      "-DGGML_BACKEND_DL=ON"
      "-DGGML_CPU_ALL_VARIANTS=ON"
      "-DGGML_BACKEND_DIR=${placeholder "out"}/lib"
      # The source carries no .git: the commit llama-bench reports is given.
      "-DLLAMA_BUILD_COMMIT=00af635"
      "-DLLAMA_CURL=OFF"
      "-DLLAMA_BUILD_TESTS=OFF"
      "-DCMAKE_BUILD_WITH_INSTALL_RPATH=ON"
      "-DCMAKE_INSTALL_RPATH=${placeholder "out"}/lib"
    ];
    # The two programs R4 runs, their libraries and every CPU variant.
    buildPhase = ''
      cmake --build . -j$NIX_BUILD_CORES --target llama-bench llama-batched-bench
    '';
    installPhase = ''
      mkdir -p $out/bin $out/lib
      cp bin/llama-bench bin/llama-batched-bench $out/bin/
      find . -name '*.so*' -exec cp -P {} $out/lib/ \;
    '';
  };
  # The modules as NixOS stage 1 takes them: the kernel modules output
  # as a tree, and no firmware, as neither virtio driver loads any.
  modules = pkgs.makeModulesClosure {
    kernel = pkgs.aggregateModules [ (lib.getOutput "modules" kernel) ];
    firmware = pkgs.runCommand "no-firmware" { } "mkdir -p $out/lib/firmware";
    rootModules = [
      "virtio_pci"
      "virtio_blk"
    ];
  };
  init = pkgs.writeScript "init" ''
    #!${pkgs.busybox}/bin/sh
    export PATH=${llamaCpp}/bin:${pkgs.busybox}/bin
    mkdir -p /proc /sys /dev /tmp
    mount -t proc proc /proc
    mount -t sysfs sys /sys
    mount -t devtmpfs dev /dev
    for m in virtio_pci virtio_blk; do
      ${pkgs.kmod}/bin/modprobe -d ${modules} "$m"
    done
    n=0
    while [ ! -b /dev/vda ] && [ "$n" -lt 100 ]; do sleep 0.1; n=$((n + 1)); done
    echo "llama-guest: $(nproc) CPUs, $(sed -n 's/MemTotal: *//p' /proc/meminfo)"
    tr -d '\000' < /dev/vda > /tmp/job.sh
    sh /tmp/job.sh
    echo "llama-guest: done"
    poweroff -f
  '';
  initrd = pkgs.makeInitrd {
    contents = [
      {
        object = init;
        symlink = "/init";
      }
    ];
  };
in
pkgs.runCommand "llama-guest" { } ''
  mkdir -p $out/bin
  ln -s ${kernel}/bzImage $out/bzImage
  ln -s ${initrd}/initrd $out/initrd
  ln -s ${pkgs.qemu}/bin/qemu-system-x86_64 $out/bin/qemu-system-x86_64
  ln -s ${llamaCpp} $out/llama.cpp
''
