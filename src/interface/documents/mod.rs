//! Optional versioned layouts. Supply text explicitly. The adapter has no
//! filesystem, watcher, callbacks, event execution or live content.
mod schema;

use super::{Bindings, Bound, Definition, Invalid};
use content_addressable::{canonical, ContentAddressable, ContentError};
use schema::Document;
use std::fmt;

/// The host chooses the syntax. Neither format implies a source location.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// One JSON object.
    Json,
    /// One YAML document.
    Yaml,
}

/// Syntax errors include a path plus a line and column when the parser
/// provides them. Structural and binding failures use the core's paths.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// The text did not match the closed document grammar.
    Syntax {
        /// Nearest known field or container.
        path: String,
        /// One-based line and column.
        location: Option<(usize, usize)>,
        /// Format-specific diagnostic.
        message: String,
    },
    /// The described layout could not be bound.
    Invalid(Invalid),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Syntax { path, message, .. } => write!(f, "{path}: {message}"),
            Self::Invalid(err) => err.fmt(f),
        }
    }
}
impl std::error::Error for Error {}

// A frame is a newtype in the Rust API and a named children field in the document.
pub(super) fn children<S: serde::Serializer>(
    children: &[super::Node],
    serializer: S,
) -> Result<S::Ok, S::Error> {
    use serde::Serialize;
    #[derive(Serialize)]
    struct Children<'a> {
        children: &'a [super::Node],
    }
    Children { children }.serialize(serializer)
}

impl ContentAddressable for Definition {
    fn canonical_form(&self) -> Result<Vec<u8>, ContentError> {
        canonical::to_canonical_dagcbor(self)
    }
}

/// Decode exactly one description and validate it against the same bindings
/// as a Rust definition. Apply the returned layout only on success.
///
/// # Errors
/// Rejects syntax errors, duplicate keys, unsupported fields, invalid layouts
/// and unresolved or mismatched sources.
pub fn read(text: &str, format: Format, bindings: &Bindings) -> Result<Bound, Error> {
    let document: Document = match format {
        Format::Json => {
            let mut parser = serde_json::Deserializer::from_str(text);
            let value = serde_path_to_error::deserialize(&mut parser)
                .map_err(|e| json_error(e.path().to_string(), e.inner()))?;
            parser.end().map_err(|e| json_error(".".into(), &e))?;
            value
        }
        Format::Yaml => {
            let parser = yaml_serde::Deserializer::from_str(text);
            serde_path_to_error::deserialize(parser).map_err(|e| Error::Syntax {
                path: e.path().to_string(),
                location: e.inner().location().map(|loc| (loc.line(), loc.column())),
                message: e.into_inner().to_string(),
            })?
        }
    };
    document
        .into_definition()
        .and_then(|def| def.bind(bindings))
        .map_err(Error::Invalid)
}

fn json_error(path: String, e: &serde_json::Error) -> Error {
    Error::Syntax {
        path,
        location: Some((e.line(), e.column())),
        message: e.to_string(),
    }
}

/// Export only the validated description. No editing state is accessible
/// through this API.
///
/// # Errors
/// Reports a format-specific serialization error.
pub fn write(layout: &Bound, format: Format) -> Result<String, String> {
    match format {
        Format::Json => {
            serde_json::to_string_pretty(layout.definition()).map_err(|e| e.to_string())
        }
        Format::Yaml => yaml_serde::to_string(layout.definition()).map_err(|e| e.to_string()),
    }
}
