// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! Every capability the kernel knows, with the bit it occupies.
use super::table::capability_table;
capability_table! {
    CoreExec = 1 << 0,
    #[doc = "Enforces nothing."] IO = 1 << 1,
    Network = 1 << 2,
    IPC = 1 << 3,
    Memory = 1 << 4,
    Crypto = 1 << 5,
    FileSystem = 1 << 6,
    #[doc = "Enforces nothing."] Hardware = 1 << 7,
    Debug = 1 << 8,
    Admin = 1 << 9,
    RegisterService = 1 << 10,
    GraphicsDisplayQuery = 1 << 11,
    GraphicsSurfaceCreate = 1 << 12,
    GraphicsSurfaceMap = 1 << 13,
    GraphicsPresent = 1 << 14,
    #[doc = "Enumerate-only. Claiming a device is `Driver`."] DeviceEnum = 1 << 15,
    Driver = 1 << 16,
    /// Map a slice of the BAR of a claimed device into the address space of the holder.
    Mmio = 1 << 17,
    /// Bind a claimed device interrupt to a kernel-delivered notification slot.
    Irq = 1 << 18,
    /// Receive a DMA-coherent buffer a claimed device may read or write through.
    Dma = 1 << 19,
    /// Mint a PIO grant on a port BAR; the kernel runs `in` and `out` on its ports.
    Pio = 1 << 20,
    InputSource = 1 << 21,
    TimeSet = 1 << 22,
    /// Attribute the parent of a capsule load to a kernel-attested pid other than the caller.
    SpawnBroker = 1 << 23,
    /// Launch for the user beyond the caps of the launcher, or spawn another embedded app.
    SpawnWindow = 1 << 24,
    /// Terminate a process the caller does not parent.
    ProcessControl = 1 << 25,
    StoreWrite = 1 << 26,
    /// Enrol a signing root, so capsules built on this machine run on it.
    EnrolDevRoot = 1 << 27,
    Keyring = 1 << 28,
    Entropy = 1 << 29,
    /// Reach the marketplace and install a capsule: those of the installer, those of not every window.
    AppInstall = 1 << 30,
    /// Read the attestation registry: running capsules, their measurements and masks.
    AttestRead = 1 << 31,
    /// Host unverified code: a process with no capabilities whose refused syscalls it answers.
    ForeignExec = 1 << 32,
    /// Mint a proof that this machine agreed to run bytes it installed itself.
    LocalSign = 1 << 33,
    /// Stream a file into the data volume, kept only if it hashes to the digest named first.
    StreamImport = 1 << 34,
    /// Receive the TPM-derived device secret, the witness of the anonymous proof: those of nonos.prove.
    DeviceSecret = 1 << 35,
    /// Drain and wait on the raw input ring, every keystroke: input_router alone.
    InputConsumer = 1 << 36,
    #[doc = "Camera frames; held by no capsule yet."] CameraCapture = 1 << 37,
    #[doc = "Microphone samples, held as camera frames are."] MicrophoneCapture = 1 << 38,
    #[doc = "Copy the whole screen; held by no capsule yet."] ScreenCapture = 1 << 39,
    /// Keep the files of the person on the data volume, by object number: the user-files broker alone.
    UserFiles = 1 << 40,
    /// Run the AML of the firmware: its tables, regions, ports and the late PCI probe: capsule_acpi alone.
    AcpiOwner = 1 << 41,
    /// Push a policy decision to the kernel: capsule_policy alone.
    PolicyPush = 1 << 42,
    /// Power the machine off or reset it, wiping on the way: capsule_power and those of capsule_acpi.
    PowerControl = 1 << 43,
    /// Start a signed program from the store as the child of the caller, inside the caps of the caller.
    ProcessSpawn = 1 << 44,
    /// Seal and admit what a developer workbench built, for that workbench alone: the
    //those of / workbench personality, and never ambient (process/core/table/ambient.rs).
    Workbench = 1 << 45,
    /// Put a hand-built IP packet on the lab card, past the stack: those of net.raw, in a lab build alone.
    RawNetInject = 1 << 46,
    /// Read every frame the lab card hears, other hosts' included: those of net.raw, in a lab build alone.
    RawNetCapture = 1 << 47,
    /// Read the packages data drive (toolchain trees): those of the vfs.
    DrivePackages = 1 << 48,
    /// Read the models data drive: those of engine.tide.
    DriveModels = 1 << 49,
    /// Redirect a thread of its own process at its next return to user mode
    /// (MkThreadRedirect, ADR 0002). Optional, and never ambient.
    ThreadRedirect = 1 << 50,
    /// Read the TPM endorsement key, its certificate and the attestation key, and
    /// activate a registrar credential (MkEnroll without AkSign): held by nsh.attest alone.
    Enrol = 1 << 51,
}
