// SPDX-License-Identifier: GPL-3.0-or-later

//! Parser state identifiers.

/// States of the VT500-style streaming state machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum State {
    Ground,
    Escape,
    EscapeIntermediate,
    CsiEntry,
    CsiParam,
    CsiIntermediate,
    CsiIgnore,
    OscString,
    OscEscape,
    DcsEntry,
    DcsParam,
    DcsIntermediate,
    DcsPassthrough,
    DcsEscape,
    DcsIgnore,
    DcsIgnoreEscape,
    ApcString,
    ApcEscape,
    SosPmString,
    SosPmEscape,
}
