// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The test tools of a development image ask for the optional Debug of their
//! signed manifests at their registry entries, so their results reach the
//! serial log; a release kernel registers none of them, and no other tool
//! asks Debug that did not before. Read from the registrations of the kernel,
//! evaluated per build, and weighed by the spawn caps arithmetic.

#[cfg(test)]
mod eval;
#[cfg(test)]
mod read;
#[cfg(test)]
mod registry;
#[cfg(test)]
mod strip_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod world;
