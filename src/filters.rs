// Askama's filter macro generates an inline method with a fixed Result-based signature.
#![allow(clippy::inline_always, clippy::unnecessary_wraps, clippy::unused_self)]

use askama::{Result, Values};
use markdown::{CompileOptions, Options};

pub fn render_markdown(markdown: &str) -> String {
    markdown::to_html_with_options(
        markdown,
        &Options {
            compile: CompileOptions {
                allow_dangerous_html: true,
                ..CompileOptions::default()
            },
            ..Options::default()
        },
    )
    .unwrap_or_else(|_| markdown::to_html(markdown))
}

/// Convert Markdown input to HTML so templates can render it directly.
#[askama::filter_fn]
pub fn markdown_html(markdown: &str, _: &dyn Values) -> Result<String> {
    Ok(render_markdown(markdown))
}
