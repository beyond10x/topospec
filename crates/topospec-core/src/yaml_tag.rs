//! Finds an explicit YAML tag (`!local`, `!!binary`, `!`) in a text.
//!
//! `serde_yaml_ng` resolves the core `!!` tags and reads `!!binary` as plain text, so a tag is
//! invisible to a deserializer. This pass reads the events of the same parser it uses
//! (libyaml, through `unsafe-libyaml`), so both passes agree on what the text holds.

use std::ffi::CStr;
use std::mem::MaybeUninit;
use std::ptr::addr_of_mut;

use unsafe_libyaml as libyaml_unsafe;

/// An explicit tag and where it starts, 1-based.
pub struct Tag {
    pub tag: String,
    pub line: u64,
    pub column: u64,
}

/// The first explicit tag on a scalar, a sequence or a mapping of `text`, or `None` when there
/// is none or the text does not parse (the deserializer reports that).
pub fn first_tag(text: &str) -> Option<Tag> {
    let mut parser = Box::new(MaybeUninit::<libyaml_unsafe::yaml_parser_t>::uninit());
    let parser = parser.as_mut_ptr();
    // SAFETY: `parser` points at memory owned by the box above, which outlives every call here
    // and does not move. `text` outlives the parser, which reads it as its input. Each event is
    // read only after `yaml_parser_parse` filled it, and is deleted before the next one; the
    // parser is deleted once, on every path out of the loop.
    unsafe {
        if libyaml_unsafe::yaml_parser_initialize(parser).fail {
            return None;
        }
        libyaml_unsafe::yaml_parser_set_encoding(parser, libyaml_unsafe::YAML_UTF8_ENCODING);
        libyaml_unsafe::yaml_parser_set_input_string(parser, text.as_ptr(), text.len() as u64);
        let mut event = MaybeUninit::<libyaml_unsafe::yaml_event_t>::uninit();
        let found = loop {
            let event = addr_of_mut!(*event.as_mut_ptr());
            if libyaml_unsafe::yaml_parser_parse(parser, event).fail {
                break None;
            }
            let tag = match (*event).type_ {
                libyaml_unsafe::YAML_SCALAR_EVENT => (*event).data.scalar.tag,
                libyaml_unsafe::YAML_SEQUENCE_START_EVENT => (*event).data.sequence_start.tag,
                libyaml_unsafe::YAML_MAPPING_START_EVENT => (*event).data.mapping_start.tag,
                _ => std::ptr::null_mut(),
            };
            let end = (*event).type_ == libyaml_unsafe::YAML_STREAM_END_EVENT;
            let found = (!tag.is_null()).then(|| Tag {
                tag: CStr::from_ptr(tag.cast()).to_string_lossy().into_owned(),
                line: (*event).start_mark.line + 1,
                column: (*event).start_mark.column + 1,
            });
            libyaml_unsafe::yaml_event_delete(event);
            if found.is_some() {
                break found;
            }
            if end {
                break None;
            }
        };
        libyaml_unsafe::yaml_parser_delete(parser);
        found
    }
}
