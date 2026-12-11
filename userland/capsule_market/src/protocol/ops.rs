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

/* The op numbers its clients send, from the one place they are defined. */
pub(in super::super) use nonos_market_proto::{
    OP_GET_APP, OP_GET_COMMERCE, OP_GET_LINUX_POLICY, OP_GET_LOGO, OP_GET_REBUILT, OP_GET_RELEASE,
    OP_GET_REVIEWS, OP_HEALTHCHECK, OP_INSTALL_READY, OP_LIST_APPS, OP_LOAD_INDEX,
    OP_PUBLISH_LOCAL, OP_PUT_REVIEW, OP_SHARE_REVIEWS, OP_TRUST_LOCAL, OP_UNTRUST_LOCAL,
    OP_WRITE_REVIEW,
};
