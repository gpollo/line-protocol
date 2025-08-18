#![doc = include_str!("../../README.md")]

mod builder;
mod field;
mod tag;
mod timestamp;

pub use crate::builder::*;
pub use crate::field::*;
pub use crate::tag::*;
pub use crate::timestamp::*;

/// Defines a type that may be converted to a line protocol string.
pub trait LineProtocol {
    fn to_line_protocol(&self) -> Option<String>;
}

/// Derive macro for [`LineProtocol`].
///
/// # Named Struct
///
/// This macro supports named structs.
///
/// * `#[line_protocol(measurement = "...")]` must be defined once on the type.
/// * `#[line_protocol(tag)]` may be used to define tags.
/// * `#[line_protocol(field)]` must be used at least once to define a field.
/// * `#[line_protocol(timestamp)]` may be used once to define the timestamp.
/// * `#[line_protocol(rename = "...")]` to rename the tags/fields.
///
/// ## Example
///
/// ```
/// use std::time::SystemTime;
/// use line_protocol::LineProtocol;
///
/// #[derive(LineProtocol)]
/// #[line_protocol(measurement = "power")]
/// struct PowerMeasurement {
///     #[line_protocol(tag)]
///     room: String,
///     #[line_protocol(tag)]
///     outlet: String,
///     #[line_protocol(field)]
///     current: f32,
///     #[line_protocol(field)]
///     voltage: f32,
///     #[line_protocol(timestamp)]
///     timestamp: SystemTime,
/// }
/// ```
///
/// # Unnamed Struct
///
/// This macro supports unnamed structs, although it is not recommended.
///
/// * It works almost the same way as for named structs.
/// * `#[line_protocol(rename = "...")]` must be used on all tags/fields.
///
/// ## Example
///
/// ```
/// use std::time::SystemTime;
/// use line_protocol::LineProtocol;
///
/// #[derive(LineProtocol)]
/// #[line_protocol(measurement = "temperature")]
/// struct TemperatureMeasurement(
///     #[line_protocol(tag, rename = "room")]
///     String,
///     #[line_protocol(field, rename = "temperature")]
///     f32,
///     #[line_protocol(timestamp)]
///     SystemTime,
/// );
/// ```
///
/// # Notes
///
/// If you're using a `String` or a `&str` as a tag, it will get double-quoted if they string contains spaces.
pub use line_protocol_derive::LineProtocol;

/// Derive macro for [`LineProtocolTag`].
///
/// # Enum Type
///
/// This macro supports enum type. It may have fields, but they are ignored.
///
/// * `#[line_protocol(case = "...")]` may be used to automatically rename the all variants.
///   * The possible choices is currently `kebab` (default), `pascal` or `snake`.
/// * `#[line_protocol(rename = "...")]` may be used to rename individual variants.
///
/// ## Example
///
/// ```
/// use line_protocol::LineProtocolTag;
///
/// #[derive(LineProtocolTag)]
/// #[line_protocol(case = "kebab")]
/// enum Station {
///     PowerStation1,
///     PowerStation2,
///     PowerStation3,
///     #[line_protocol(rename = "thermal-station-1")]
///     ThermalChamber1,
///     #[line_protocol(rename = "thermal-station-2")]
///     ThermalChamber2,
/// }
/// ```
pub use line_protocol_derive::LineProtocolTag;
