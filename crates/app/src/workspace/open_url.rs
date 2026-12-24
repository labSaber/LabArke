// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! Opening an external URL in the system browser, shared by links across the UI.

use std::borrow::Cow;

use gpui::{AnyElement, App, ClickEvent, Window, prelude::*};

use crate::a11y::A11yExt as _;
use crate::keynav::KeyStop as _;

/// Opens `url` in the system's browser (or records it in tests).
pub(crate) fn open_url(url: &str, cx: &mut App) {
    if url.is_empty() {
        return;
    }
    #[cfg(test)]
    cx.default_global::<OpenedUrls>().0.push(url.to_owned());
    #[cfg(all(not(test), windows))]
    {
        let _ = cx;
        let url = url.to_string();
        crate::explorer::spawn_thread("open-url", move || {
            let _ = std::process::Command::new("rundll32.exe")
                .args(["url.dll,FileProtocolHandler", &url])
                .spawn();
        });
    }
    #[cfg(all(not(test), not(windows)))]
    cx.open_url(url);
}

#[cfg(test)]
#[derive(Default)]
pub(crate) struct OpenedUrls(pub(crate) Vec<String>);

#[cfg(test)]
impl gpui::Global for OpenedUrls {}

/// A standard button used by pages outside the update flow.
pub(super) fn button(
    id: &'static str,
    label: Cow<'static, str>,
    primary: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    use crate::components::{Button, ButtonVariant};
    let label = gpui::SharedString::from(label.into_owned());
    Button::new(id, label.clone())
        .variant(if primary {
            ButtonVariant::Primary
        } else {
            ButtonVariant::Standard
        })
        .into_div()
        .debug_selector(move || id.to_owned())
        .a11y_lazy(gpui::Role::Button, || label.to_string())
        .key_stop()
        .on_click(on_click)
        .into_any_element()
}
