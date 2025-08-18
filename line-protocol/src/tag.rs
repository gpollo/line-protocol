use std::fmt::Write;

/// Defines a type that can be written as a line protocol tag.
pub trait LineProtocolTag {
    /// Writes the key-value pair with a leading comma.
    fn write_key_value_with_comma(&self, buffer: &mut String, key: &str);
}

/// If your string contains spaces, it will be double-quoted.
impl LineProtocolTag for &str {
    fn write_key_value_with_comma(&self, buffer: &mut String, key: &str) {
        if self.contains(char::is_whitespace) {
            write!(buffer, ",{}={:?}", key, self).unwrap();
        } else {
            write!(buffer, ",{}={}", key, self).unwrap();
        }
    }
}

/// If your string contains spaces, it will be double-quoted.
impl LineProtocolTag for str {
    fn write_key_value_with_comma(&self, buffer: &mut String, key: &str) {
        (&self).write_key_value_with_comma(buffer, key);
    }
}

/// If your string contains spaces, it will be double-quoted.
impl LineProtocolTag for String {
    fn write_key_value_with_comma(&self, buffer: &mut String, key: &str) {
        self.as_str().write_key_value_with_comma(buffer, key);
    }
}

impl<V> LineProtocolTag for Option<V>
where
    V: LineProtocolTag,
{
    fn write_key_value_with_comma(&self, buffer: &mut String, key: &str) {
        if let Some(value) = self {
            value.write_key_value_with_comma(buffer, key)
        }
    }
}
