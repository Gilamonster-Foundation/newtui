// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Shawn Hartsock and contributors
// Modified for NewtUI. Only the default Markdown renderer is included.

//! Temporary Ratatui 0.30 port of the Scrybe 0.7.0 rendering surface.

pub mod render;
pub mod view;

pub use render::{render, render_source};
pub use view::{MarkdownView, MarkdownViewState};
