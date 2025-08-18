use std::fmt::Write;

use crate::field::LineProtocolField;
use crate::tag::LineProtocolTag;
use crate::timestamp::LineProtocolTimestamp;

/// Helper type for building a line protocol string.
#[derive(Default)]
pub struct LineProtocolBuilder(String);

impl LineProtocolBuilder {
    pub fn measurement(mut self, measurement: &str) -> LineProtocolBuilderTags {
        write!(&mut self.0, "{}", measurement).unwrap();
        LineProtocolBuilderTags(self.0)
    }
}

/// Helper type for building a line protocol string (tags insertion).
pub struct LineProtocolBuilderTags(String);

impl LineProtocolBuilderTags {
    pub fn tag<T>(mut self, key: &str, value: &T) -> LineProtocolBuilderTags
    where
        T: LineProtocolTag + ?Sized,
    {
        value.write_key_value_with_comma(&mut self.0, key);
        LineProtocolBuilderTags(self.0)
    }

    pub fn field<F>(mut self, key: &str, value: &F) -> LineProtocolBuilderFields
    where
        F: LineProtocolField + ?Sized,
    {
        let inserted = value.write_key_value_with_space(&mut self.0, key);
        LineProtocolBuilderFields(self.0, inserted)
    }
}

/// Helper type for building a line protocol string (fields insertion).
pub struct LineProtocolBuilderFields(String, bool);

impl LineProtocolBuilderFields {
    pub fn field<F>(mut self, key: &str, value: &F) -> LineProtocolBuilderFields
    where
        F: LineProtocolField + ?Sized,
    {
        let mut inserted = self.1;

        if !self.1 {
            inserted = value.write_key_value_with_space(&mut self.0, key);
        } else {
            value.write_key_value_with_comma(&mut self.0, key);
        }

        LineProtocolBuilderFields(self.0, inserted)
    }

    pub fn timestamp<T>(mut self, value: &T) -> LineProtocolBuilderTimestamp
    where
        T: LineProtocolTimestamp,
    {
        value.write_value_with_space(&mut self.0);
        LineProtocolBuilderTimestamp(self.0, self.1)
    }

    pub fn build(self) -> Option<String> {
        if self.1 { Some(self.0) } else { None }
    }
}

/// Helper type for building a line protocol string (timestamp insertion).
pub struct LineProtocolBuilderTimestamp(String, bool);

impl LineProtocolBuilderTimestamp {
    pub fn build(self) -> Option<String> {
        if self.1 { Some(self.0) } else { None }
    }
}
