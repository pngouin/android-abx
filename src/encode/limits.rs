use std::io::{self, Write};

use quick_xml::events::BytesStart;

use crate::{AbxError, Limit, Result};

/// Limits for [`xml_to_abx_with_limits`](crate::xml_to_abx_with_limits).
///
/// Every limit is off by default. Set the ones you need with the methods of the
/// same name, or assign the fields. A document that reaches a limit exactly is
/// accepted.
///
/// # Examples
///
/// ```
/// use android_abx::XmlToAbxLimits;
///
/// let limits = XmlToAbxLimits::default()
///     .max_depth(64)
///     .max_output_bytes(16 * 1024 * 1024);
/// assert_eq!(limits.max_depth, Some(64));
/// assert_eq!(limits.max_elements, None);
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct XmlToAbxLimits {
    /// Maximum number of elements in the document.
    pub max_elements: Option<u64>,
    /// Maximum number of attributes on one element.
    pub max_attributes_per_element: Option<u32>,
    /// Maximum number of elements open at the same time. The root has depth 1.
    pub max_depth: Option<u32>,
    /// Maximum length of an element or attribute name, in bytes.
    pub max_name_bytes: Option<u32>,
    /// Maximum size of the ABX output in bytes, header included.
    pub max_output_bytes: Option<u64>,
}

impl XmlToAbxLimits {
    /// Sets the maximum number of elements in the document.
    #[must_use]
    pub const fn max_elements(mut self, max: u64) -> Self {
        self.max_elements = Some(max);
        self
    }

    /// Sets the maximum number of attributes on one element.
    #[must_use]
    pub const fn max_attributes_per_element(mut self, max: u32) -> Self {
        self.max_attributes_per_element = Some(max);
        self
    }

    /// Sets the maximum number of elements open at the same time.
    #[must_use]
    pub const fn max_depth(mut self, max: u32) -> Self {
        self.max_depth = Some(max);
        self
    }

    /// Sets the maximum length of an element or attribute name, in bytes.
    #[must_use]
    pub const fn max_name_bytes(mut self, max: u32) -> Self {
        self.max_name_bytes = Some(max);
        self
    }

    /// Sets the maximum size of the ABX output in bytes, header included.
    #[must_use]
    pub const fn max_output_bytes(mut self, max: u64) -> Self {
        self.max_output_bytes = Some(max);
        self
    }
}

fn check(limit: Limit, value: u64, max: Option<u64>) -> Result<()> {
    match max {
        Some(max) if value > max => Err(AbxError::LimitExceeded { limit, max }),
        _ => Ok(()),
    }
}

/// Counts what the limits bound while a document is converted.
pub(super) struct LimitChecker<'a> {
    limits: &'a XmlToAbxLimits,
    elements: u64,
    depth: u64,
}

impl<'a> LimitChecker<'a> {
    pub(super) fn new(limits: &'a XmlToAbxLimits) -> Self {
        LimitChecker {
            limits,
            elements: 0,
            depth: 0,
        }
    }

    pub(super) fn open_element(&mut self, start: &BytesStart) -> Result<()> {
        self.elements += 1;
        self.depth += 1;
        check(Limit::Elements, self.elements, self.limits.max_elements)?;
        check(
            Limit::Depth,
            self.depth,
            self.limits.max_depth.map(u64::from),
        )?;
        self.name(start.name().as_ref())
    }

    pub(super) fn close_element(&mut self) {
        self.depth = self.depth.saturating_sub(1);
    }

    pub(super) fn attribute(&self, count: u64, name: &[u8]) -> Result<()> {
        check(
            Limit::AttributesPerElement,
            count,
            self.limits.max_attributes_per_element.map(u64::from),
        )?;
        self.name(name)
    }

    fn name(&self, name: &[u8]) -> Result<()> {
        check(
            Limit::NameBytes,
            name.len() as u64,
            self.limits.max_name_bytes.map(u64::from),
        )
    }
}

#[derive(Debug, thiserror::Error)]
#[error("output limit of {0} bytes exceeded")]
struct OutputLimitExceeded(u64);

/// Refuses any write that would take the output past `max` bytes.
pub(super) struct LimitedWriter<W> {
    inner: W,
    written: u64,
    max: Option<u64>,
}

impl<W: Write> LimitedWriter<W> {
    pub(super) fn new(inner: W, max: Option<u64>) -> Self {
        LimitedWriter {
            inner,
            written: 0,
            max,
        }
    }

    pub(super) fn into_inner(self) -> W {
        self.inner
    }
}

impl<W: Write> Write for LimitedWriter<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if let Some(max) = self.max {
            if buf.len() as u64 > max - self.written {
                return Err(io::Error::other(OutputLimitExceeded(max)));
            }
        }
        let n = self.inner.write(buf)?;
        self.written += n as u64;
        Ok(n)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

pub(super) fn output_limit_error(e: AbxError) -> AbxError {
    if let AbxError::Io(io) = &e {
        if let Some(OutputLimitExceeded(max)) = io.get_ref().and_then(|e| e.downcast_ref()) {
            return AbxError::LimitExceeded {
                limit: Limit::OutputBytes,
                max: *max,
            };
        }
    }
    e
}
