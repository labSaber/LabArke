// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! Quit lifecycle retained after removing the built-in updater.
//!
//! Only the quit reason and the check for running file operations remain; no background
//! update download, installer or restart logic exists any more.

use std::sync::atomic::{AtomicU8, Ordering};

use gpui::App;

pub(crate) fn window_wanted() {}

pub(crate) fn mark_resident(_resident: bool, _background: bool) {}

pub(crate) fn last_window_closed(_cx: &mut App) {}

/// Whether a file operation runs or waits for its turn.
pub(crate) fn ops_running(cx: &App) -> bool {
    crate::op_center::OpCenter::jobs(cx)
        .iter()
        .any(crate::op_center::Job::running)
}

/// Why Arke quits, for [`on_quit`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum QuitReason {
    /// Tray Exit, or the last window closed without background mode: the update goes in.
    User = 1,
    /// An update restarts Arke.
    Update = 2,
    /// Asked by another process (the installer's `--quit`, the uninstaller) or by Remove Arke.
    Other = 3,
}

static QUIT_REASON: AtomicU8 = AtomicU8::new(0);

/// Quits, or once the running file operations are done (`finish_first.rs`).
pub(crate) fn quit(reason: QuitReason, cx: &mut App) {
    if crate::finish_first::busy(cx) {
        crate::finish_first::quit_after(reason, cx);
    } else {
        quit_now(reason, cx);
    }
}

/// Quits, noting why for [`on_quit`].
pub(crate) fn quit_now(reason: QuitReason, cx: &mut App) {
    note_quit(reason);
    cx.quit();
}

/// Whether Arke was told to quit (tests: there `cx.quit` does nothing).
#[cfg(test)]
pub(crate) fn quit_noted() -> bool {
    QUIT_REASON.load(Ordering::Relaxed) != 0
}

/// Notes why Arke is about to quit.
pub(crate) fn note_quit(reason: QuitReason) {
    QUIT_REASON.store(reason as u8, Ordering::Relaxed);
}

/// Why Arke is quitting, as noted ([`note_quit`]); `None` when nothing was (Windows ending the
/// session, a quit that didn't say). Read before [`on_quit`], which uses it up.
pub(crate) fn quit_reason() -> Option<QuitReason> {
    match QUIT_REASON.load(Ordering::Relaxed) {
        1 => Some(QuitReason::User),
        2 => Some(QuitReason::Update),
        3 => Some(QuitReason::Other),
        _ => None,
    }
}

/// Consumes the quit reason without applying any update.
pub(crate) fn on_quit(_cx: &mut App) {
    QUIT_REASON.store(0, Ordering::Relaxed);
}
