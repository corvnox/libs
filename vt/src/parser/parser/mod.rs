// SPDX-License-Identifier: GPL-3.0-or-later

//! Parser core: persistent state, reset and byte dispatch.

mod dispatch;
mod lifecycle;
mod model;

pub use model::Parser;
