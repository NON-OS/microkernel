// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The pure parts of the market reviews (capsule_market src/reviews), each
//! named as there: the book and pools, who may put, the receipt writer, and
//! the file steps of the reviews and the review key on any disk.

#[path = "../../capsule_market/src/reviews/book.rs"]
pub mod book;
#[path = "../../capsule_market/src/reviews/disk.rs"]
pub mod disk;
#[path = "../../capsule_market/src/reviews/files.rs"]
pub mod files;
#[path = "../../capsule_market/src/reviews/mine.rs"]
pub mod mine;
#[path = "../../capsule_market/src/reviews/pool.rs"]
pub mod pool;
#[path = "../../capsule_market/src/reviews/status.rs"]
pub mod status;
#[path = "../../capsule_market/src/reviews/writer.rs"]
pub mod writer;
