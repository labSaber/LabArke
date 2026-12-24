// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! The welcome page's tour clips, built into the exe (`build.rs`, `pictures.rs`).

use std::borrow::Cow;

/// A tour clip's picture, a WebP for each theme.
#[derive(Clone)]
pub(crate) struct Media {
    light: Cow<'static, [u8]>,
    dark: Cow<'static, [u8]>,
}

impl Media {
    /// The dark theme's picture, or the light theme's.
    pub(crate) fn of(&self, dark: bool) -> Cow<'static, [u8]> {
        if dark {
            self.dark.clone()
        } else {
            self.light.clone()
        }
    }
}

type BuiltMedia = (&'static str, Option<&'static [u8]>, Option<&'static [u8]>);

include!(concat!(env!("OUT_DIR"), "/pictures.rs"));

/// The welcome page's clip named `name`, one of those in `assets/tour`.
pub(crate) fn tour_clip(name: &str) -> Option<Media> {
    let (_, light, dark) = TOUR.iter().find(|(n, ..)| *n == name)?;
    Some(Media {
        light: Cow::Borrowed((*light)?),
        dark: Cow::Borrowed((*dark)?),
    })
}
