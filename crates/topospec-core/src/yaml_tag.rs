//! Finds an explicit YAML tag (`!local`, `!!binary`, `!`) in a text.
//!
//! `serde_yaml_ng` resolves the core `!!` tags and reads `!!binary` as plain text, so a tag is
//! invisible to a deserializer. This pass reads the text's events with `saphyr-parser`, a YAML
//! 1.2 parser in safe Rust, and reports the first tag on a scalar, a sequence or a mapping.

use saphyr_parser::{Event, Parser};

/// An explicit tag and where it starts.
pub struct Tag {
    pub tag: String,
    pub line: usize,
    pub column: usize,
}

/// The first explicit tag of `text`, `Ok(None)` when it holds none, or the parser's error when
/// it cannot read a text the deserializer accepted.
pub fn first_tag(text: &str) -> Result<Option<Tag>, String> {
    for event in Parser::new_from_str(text) {
        let (event, span) = event.map_err(|error| error.to_string())?;
        let tag = match event {
            Event::Scalar(_, _, _, tag)
            | Event::SequenceStart(_, tag)
            | Event::MappingStart(_, tag) => tag,
            _ => None,
        };
        if let Some(tag) = tag {
            return Ok(Some(Tag {
                tag: format!("{}{}", tag.handle, tag.suffix),
                line: span.start.line(),
                column: span.start.col() + 1,
            }));
        }
    }
    Ok(None)
}
