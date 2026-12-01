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

//! Git for the NONOS terminal, from scratch and `no_std`.
//!
//! Every object is named by the SHA-1 of its framed bytes. This crate is that
//! model, packfiles both ways, the wire protocol, and clone and push over a
//! transport it does not implement. It has to agree with real git bit for bit,
//! so it is checked against real git rather than against itself.

#![cfg_attr(not(test), no_std)]

extern crate alloc;

mod commit;
pub(crate) mod config;
mod diff;
mod index;
mod merge;
mod object;
mod odb;
mod oid;
mod pack;
mod refs;
mod remote;
mod repo;
mod sha1;
mod storage;
mod transport;
mod tree;
mod wire;
mod zlib;

pub use commit::{parse as parse_commit, Commit, CommitError, Signature};
pub use config::{
    clean_ident, config_entries, config_get, config_quote, config_set, identity, remote_url,
    set_remote, ConfigEntry, ConfigError, ConfigSetError, Identity, IdentityError,
};
pub use diff::{
    file_diff, file_diff_opts, file_diff_with, Options as DiffOptions, Side as DiffSide,
};
pub use index::{parse as parse_index, IndexEntry, IndexError};
pub use merge::{merge_file, Level as MergeLevel, Merged};
pub use object::{frame, unframe, ObjectKind};
pub use odb::{contains_object, read_object, write_object, OdbError};
pub use oid::ObjectId;
pub use pack::{
    apply_delta, build_index_rows, encode_delta, index_entries, pack_lookup, pack_lookup_in,
    read_at as read_pack_at, read_pack, write_pack, write_pack_entries, write_pack_index,
    PackEntry, PackError, PackObject, Window as PackWindow,
};
pub use refs::{
    is_valid_ref_name, read_head, ref_tips, resolve_head, resolve_rev, set_head_branch, update_ref,
    update_remote_ref, Head,
};
pub use remote::{
    clone, discover, fetch, fetch_branch, pull_ff, push, read_fetch_reply, Depth, FetchError,
    FetchReply, Fetched,
};
pub use repo::{
    abort_merge, add, check_commits, checkout, clone_into, commit, diff as diff_repo, fast_forward,
    flatten, init, is_ancestor, log, merge, merge_bases, next_shallow, nothing_to_commit,
    objects_to_send, pack_to_send, read_index, read_merge_head, read_rebase_state, read_shallow,
    rebase, rebase_abort, rebase_continue, rebase_in_progress, rebase_skip, render_status, status,
    store_pack, write_index, write_tree, CloneRequest, CommitRequest, DiffOf, Forwarded, LogEntry,
    MergeOutcome, RebaseOutcome, RebaseState, RebaseStatus, RepoError, Status, StatusHead,
    Tracking,
};
pub use repo::{Change as StatusChange, Conflict as StatusConflict};
pub use sha1::Sha1;
pub use storage::{Storage, StorageError};
pub use transport::{Transport, TransportError};
pub use tree::{parse as parse_tree, Mode, TreeEntry, TreeError};
pub use wire::{
    advertised_caps, encode_pkt, fetch_request, parse_advertisement, push_request, read_pkt,
    want_request, FetchAsk, Pkt, RefUpdate, RemoteRef, WireError, DEEPEN_ALL, MAX_HAVES,
};
pub use zlib::{compress, decompress, InflateError};

/// Encode a commit's content bytes.
pub use commit::encode as encode_commit;
/// Encode a tree's content bytes, sorting the entries into git's order.
pub use tree::encode as encode_tree;
