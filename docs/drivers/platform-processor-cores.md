# Platform: Processor cores

Part of [Platform](platform.md).

## Processor cores

NONOS 0.9.2 targets x86_64 processors from Intel and AMD; AMD machines are not
tested in this release, and the other targets are in
[Architectures](../architectures/README.md). The image build adds the
`nonos-smp` feature when `smp` is true, which is the default, and no build
profile takes it out, so every image runs on every core the firmware enables
(`nonos.toml:19-20`, [`tools/nix/config.nix:239-262`](../../tools/nix/config.nix#L239-L262 "smp")). With it,
`start_secondary_cpus` starts the [application
processors](../overview/glossary-amnesic-boot.md#application-processor) at boot and logs
`[SMP-PROOF] cpu_count=` with the number running
([`src/kernel_core/init/start_secondary.rs:21-52`](../../src/kernel_core/init/start_secondary.rs#L21-L52 "start_secondary_cpus")).

`start_aps` walks every secondary in `get_ap_list`, the list the platform
reported, and stops at `MAX_CPUS` (256) ([`src/smp/init/ap_start.rs:21-61`](../../src/smp/init/ap_start.rs#L21-L61 "MAX_CPUS"),
`src/smp/topology/detection/state.rs:32-36`, [`src/smp/constants.rs:20`](../../src/smp/constants.rs#L20 "MAX_CPUS")). It logs
how many answered and how many `cpus_online` reports, which can differ when an
AP comes up late ([`src/smp/init/ap_start.rs:79-92`](../../src/smp/init/ap_start.rs#L79-L92 "cpus_online")). The same bring-up path
serves Intel and AMD; a few other parts of the kernel read the vendor, for
example `vendor_from_leaf0` for TSC calibration
([`src/arch/x86_64/time/tsc/calibration/math.rs:29-40`](../../src/arch/x86_64/time/tsc/calibration/math.rs#L29-L40 "vendor_from_leaf0")).

Two details keep the cores in step:

- Where CPUID reports the MSR, each AP sets its `IA32_TSC_ADJUST` to the boot
  The value of CPU in `align`, so every core reads the same uptime
  ([`src/smp/ap/tsc_adjust.rs:56-63`](../../src/smp/ap/tsc_adjust.rs#L56-L63 "align"), [`src/smp/ap/tsc_adjust.rs:56-72`](../../src/smp/ap/tsc_adjust.rs#L56-L72 "align")).
- On Intel hybrid parts each core reads its kind from CPUID leaf 0x1A, and
  `wake_pass` offers a woken task to an idle performance core before an
  efficiency core ([`src/smp/topology/core_kind.rs:50-56`](../../src/smp/topology/core_kind.rs#L50-L56 "wake_pass")).

The scheduler side is in [Scheduler and SMP](../kernel/scheduler-and-smp.md).
