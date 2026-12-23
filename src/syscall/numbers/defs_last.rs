// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later
// The last variants of `SyscallNumber`, after those of defs.rs and
// defs_more.rs, and the enum with all of them. Included by defs.rs, so the
// enum is declared there.
macro_rules! syscall_numbers_last {
    ($($before:tt)*) => {
        #[repr(u64)]
        pub enum SyscallNumber {
            $($before)*
            MkForeignExec = crate::syscall::abi::tag4(b"MFEX"),
            MkLinuxRunNet = crate::syscall::abi::tag4(b"MLRN"),
            MkFamilyFact = crate::syscall::abi::tag4(b"MFAF"),
            MkServeOne = crate::syscall::abi::tag4(b"MSRV"),
            MkSealRead = crate::syscall::abi::tag4(b"MSLR"),
            MkSealNote = crate::syscall::abi::tag4(b"MSNT"),
            MkSealPeek = crate::syscall::abi::tag4(b"MSLP"),
            MkSealDrop = crate::syscall::abi::tag4(b"MSLD"),
            MkProveJob = crate::syscall::abi::tag4(b"MPJB"),
            MkLocalSign = crate::syscall::abi::tag4(b"MLSG"),
            MkDevGrant = crate::syscall::abi::tag4(b"MDGR"),
            MkLocalVerify = crate::syscall::abi::tag4(b"MLVF"),
            MkAppInstall = crate::syscall::abi::tag4(b"MAIN"),
            MkDevRootLocal = crate::syscall::abi::tag4(b"MDRO"),
            MkLocalConsent = crate::syscall::abi::tag4(b"MLCG"),
            MkLocalRestore = crate::syscall::abi::tag4(b"MLCR"),
            MkTpmOwner = crate::syscall::abi::tag4(b"MTOW"), // Interim (NKA-2026-006), until step 3.
            /// What the keyring needs to release a forge credential to a workbench member.
            MkWorkbenchOf = crate::syscall::abi::tag4(b"MWBO"),
            /// The desktop shell asks the person, on the consent strip of the kernel, for a workbench widening.
            MkWorkbenchConsent = crate::syscall::abi::tag4(b"MWBC"),
            MkAppLaunch = crate::syscall::abi::tag4(b"MAPL"),
            MkAppInstallStatus = crate::syscall::abi::tag4(b"MAIS"),
            MkAppUninstall = crate::syscall::abi::tag4(b"MAUN"),
            MkAcpiTable = crate::syscall::abi::tag4(b"MTBL"),
            MkAcpiRegion = crate::syscall::abi::tag4(b"MRGN"),
            MkAcpiPort = crate::syscall::abi::tag4(b"MRIO"),
            MkAcpiPci = crate::syscall::abi::tag4(b"MRPC"),
            MkAcpiPower = crate::syscall::abi::tag4(b"MAPW"),
            MkAcpiEvent = crate::syscall::abi::tag4(b"MAEV"),
            MkAcpiSleep = crate::syscall::abi::tag4(b"MASL"),
            MkSmbiosTable = crate::syscall::abi::tag4(b"MSMB"),
            MkAcpiCpu = crate::syscall::abi::tag4(b"MACP"),
            MkAcpiHolds = crate::syscall::abi::tag4(b"MAHO"),
            MkPciProbeFunction = crate::syscall::abi::tag4(b"MPPF"),
            MkPciDepart = crate::syscall::abi::tag4(b"MPDP"),
            MkAcpiFunctionOf = crate::syscall::abi::tag4(b"MAFO"),
            MkAcpiHwError = crate::syscall::abi::tag4(b"MAHE"),
            MkAcpiPlatformDevice = crate::syscall::abi::tag4(b"MAPD"),
            MkAcpiDeviceName = crate::syscall::abi::tag4(b"MADN"),
            MkAcpiUsbPorts = crate::syscall::abi::tag4(b"MAUP"),
            MkUsbPortFacts = crate::syscall::abi::tag4(b"MUPF"),
            MkAcpiExternalPort = crate::syscall::abi::tag4(b"MAXP"),
            MkAcpiReserved = crate::syscall::abi::tag4(b"MAMR"),
            MkAcpiProximity = crate::syscall::abi::tag4(b"MAPX"),
            MkNumaNodeOf = crate::syscall::abi::tag4(b"MNNO"),
            MkNumaDistance = crate::syscall::abi::tag4(b"MNDS"),
            MkDeviceNode = crate::syscall::abi::tag4(b"MDNN"),
            MkAcpiOscGrant = crate::syscall::abi::tag4(b"MAOG"),
            MkNumaHmat = crate::syscall::abi::tag4(b"MNHM"),
            MkAcpiLpit = crate::syscall::abi::tag4(b"MALP"),
            MkBootLogo = crate::syscall::abi::tag4(b"MBGL"),
            MkAcpiFirstPass = crate::syscall::abi::tag4(b"MAFP"),
            MkAcpiSlot = crate::syscall::abi::tag4(b"MRSL"),
            MkAcpiMeasured = crate::syscall::abi::tag4(b"MAMT"),
            MkAcpiLoaded = crate::syscall::abi::tag4(b"MALD"),
            MkAcpiThermalLimit = crate::syscall::abi::tag4(b"MATL"),
            MkTpmVendor = crate::syscall::abi::tag4(b"MTPV"),
            MkSendConsentAsk = crate::syscall::abi::tag4(b"MSCA"),
            MkSendConsentRedeem = crate::syscall::abi::tag4(b"MSCR"),
            MkSendConsentTake = crate::syscall::abi::tag4(b"MSCT"),
            MkCpuTime = crate::syscall::abi::tag4(b"MCPU"),
            MkToolchainList = crate::syscall::abi::tag4(b"MTCL"),
            MkToolchainRead = crate::syscall::abi::tag4(b"MTCR"),
            MkConsentBand = crate::syscall::abi::tag4(b"MCBD"),
            MkBootFacts = crate::syscall::abi::tag4(b"MBFC"),
            MkAppleHidRead = crate::syscall::abi::tag4(b"MAHR"),
        }
    };
}
