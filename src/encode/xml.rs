use std::io::Write;

use quick_xml::XmlVersion;
use quick_xml::events::{BytesStart, Event as XmlEvent};
use quick_xml::reader::Reader;

use super::AbxWriter;
#[cfg(doc)]
use crate::AttributeValue;
use crate::{AbxError, Event, Result};
use crate::{
    CMD_CDSECT, CMD_COMMENT, CMD_DOCDECL, CMD_ENTITY_REF, CMD_PROCESSING_INSTRUCTION, CMD_TEXT,
};

fn utf8(bytes: &[u8]) -> Result<&str> {
    std::str::from_utf8(bytes).map_err(|_| AbxError::InvalidUtf8)
}

fn xml_err(e: impl std::fmt::Display) -> AbxError {
    AbxError::Xml(e.to_string())
}

fn write_start<W: Write>(w: &mut AbxWriter<W>, start: &BytesStart) -> Result<()> {
    w.write_start_tag(utf8(start.name().as_ref())?)?;
    for attr in start.attributes() {
        let attr = attr.map_err(xml_err)?;
        let value = attr
            .normalized_value(XmlVersion::Implicit1_0)
            .map_err(xml_err)?;
        w.write_string_attribute(utf8(attr.key.as_ref())?, &value)?;
    }
    Ok(())
}

/// Encodes XML text as ABX bytes.
///
/// - Every attribute value is written as [`AttributeValue::String`]: no type is
///   inferred, so `version="3"` stays a string.
/// - The `<?xml ...?>` declaration is dropped, and
///   [`StartDocument`](Event::StartDocument)/[`EndDocument`](Event::EndDocument)
///   are added.
/// - Entity references in text become [`Event::EntityReference`]; in attribute
///   values they are decoded.
/// - Namespaces are not processed: `android:name` is a plain name.
///
/// # Errors
///
/// Returns [`AbxError::Xml`] if the XML is malformed, or
/// [`AbxError::ValueTooLong`] if a string is longer than 65,535 bytes.
///
/// # Examples
///
/// ```
/// use android_abx::{AbxParser, AttributeValue, xml_to_abx};
///
/// let data = xml_to_abx(r#"<pkg name="com.example" version="3"/>"#)?;
/// let version = AbxParser::new(&data)?.find_attribute("pkg", "version")?;
/// assert_eq!(version, Some(AttributeValue::String("3".into())));
/// # Ok::<(), android_abx::AbxError>(())
/// ```
pub fn xml_to_abx(xml: &str) -> Result<Vec<u8>> {
    xml_to_abx_into(xml, Vec::new())
}

/// Encodes XML text as ABX into any [`Write`] sink, and returns the sink.
///
/// Converts like [`xml_to_abx`], without holding the output in memory. Writes are
/// small and frequent, so wrap files and sockets in a
/// [`BufWriter`](std::io::BufWriter). The sink is not flushed. After an error, the
/// output is incomplete and should be discarded.
///
/// # Errors
///
/// Returns the same errors as [`xml_to_abx`], or [`AbxError::Io`] if writing fails.
///
/// # Examples
///
/// ```no_run
/// use std::{fs::File, io::{BufWriter, Write}};
///
/// let out = BufWriter::new(File::create("packages.abx")?);
/// android_abx::xml_to_abx_into("<packages/>", out)?.flush()?;
/// # Ok::<(), android_abx::AbxError>(())
/// ```
pub fn xml_to_abx_into<W: Write>(xml: &str, out: W) -> Result<W> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(false);

    let mut w = AbxWriter::new(out)?;
    w.write_event(&Event::StartDocument)?;

    loop {
        match reader.read_event().map_err(xml_err)? {
            XmlEvent::Start(start) => write_start(&mut w, &start)?,
            XmlEvent::Empty(start) => {
                write_start(&mut w, &start)?;
                w.write_end_tag(utf8(start.name().as_ref())?)?;
            }
            XmlEvent::End(end) => w.write_end_tag(utf8(end.name().as_ref())?)?,
            XmlEvent::Text(text) => {
                w.write_text_token(CMD_TEXT, &text.decode().map_err(xml_err)?)?;
            }
            XmlEvent::GeneralRef(entity) => {
                w.write_text_token(CMD_ENTITY_REF, &entity.decode().map_err(xml_err)?)?;
            }
            XmlEvent::CData(cdata) => w.write_text_token(CMD_CDSECT, utf8(&cdata)?)?,
            XmlEvent::Comment(comment) => w.write_text_token(CMD_COMMENT, utf8(&comment)?)?,
            XmlEvent::PI(pi) => w.write_text_token(CMD_PROCESSING_INSTRUCTION, utf8(&pi)?)?,
            XmlEvent::DocType(doctype) => w.write_text_token(CMD_DOCDECL, utf8(&doctype)?)?,
            XmlEvent::Decl(_) => {}
            XmlEvent::Eof => break,
        }
    }

    w.write_event(&Event::EndDocument)?;
    Ok(w.into_inner())
}
