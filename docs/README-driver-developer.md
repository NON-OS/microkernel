# NØNOS documentation: a driver developer

The path for a person who makes a device work under NØNOS. A driver is a
capsule in ring 3 that reaches its device only through a claim on the
hardware broker, with DMA confined by the IOMMU where the machine has one in
service.

1. [Drivers](drivers/README.md): how a device is found, how its driver
   starts and how it is confined.
2. [The hardware broker](kernel/hardware-broker.md) for the kernel side,
   then [the broker API](drivers/broker-api.md) for the driver side: list,
   claim, map, interrupts, DMA and the errors each call returns.
3. [Writing a driver](drivers/writing-a-driver.md): a whole driver capsule,
   from its manifest to its proof crate.
4. [The broker records](abi/broker.md) and [the IOMMU](kernel/iommu.md).
5. [Tests and proofs](contributing/tests-and-proofs.md): why a new driver
   ships with a proof crate.
6. [Hardware support matrix](hardware/MATRIX.md) and
   [reporting a machine](hardware/report.md).
