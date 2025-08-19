use std::time::{Duration, SystemTime};

use line_protocol::LineProtocolBuilder;

#[test]
fn test_builder_without_options() {
    let timestamp = SystemTime::UNIX_EPOCH + Duration::from_millis(10) + Duration::from_micros(99);

    assert_eq!(
        LineProtocolBuilder::default()
            .measurement("test")
            .tag("tag1", "foo")
            .tag("tag2", "bar")
            .field("field1", &123)
            .field("field2", &32.2)
            .field("field3", &true)
            .field("field4", "wow")
            .timestamp(&timestamp)
            .build(),
        Some("test,tag1=foo,tag2=bar field1=123i,field2=32.2,field3=true,field4=\"wow\" 10099000".to_string()),
    );
}

#[test]
fn test_builder_with_options() {
    let timestamp = SystemTime::UNIX_EPOCH + Duration::from_millis(12) + Duration::from_micros(59);

    assert_eq!(
        LineProtocolBuilder::default()
            .measurement("test")
            .tag("tag1", &Option::<&str>::Some("foo"))
            .tag("tag2", &Option::<&str>::None)
            .field("field1", &Option::<i64>::Some(123))
            .field("field2", &Option::<f32>::None)
            .field("field3", &Option::<bool>::Some(true))
            .field("field4", &Option::<&str>::None)
            .timestamp(&timestamp)
            .build(),
        Some("test,tag1=foo field1=123i,field3=true 12059000".to_string()),
    );

    assert_eq!(
        LineProtocolBuilder::default()
            .measurement("test")
            .tag("tag1", &Option::<&str>::None)
            .tag("tag2", &Option::<&str>::Some("bar"))
            .field("field1", &Option::<i64>::None)
            .field("field2", &Option::<f32>::Some(32.2))
            .field("field3", &Option::<bool>::None)
            .field("field4", &Option::<&str>::Some("wow"))
            .timestamp(&timestamp)
            .build(),
        Some("test,tag2=bar field2=32.2,field4=\"wow\" 12059000".to_string()),
    );
}

#[test]
fn test_builder_no_fields() {
    let timestamp = SystemTime::UNIX_EPOCH + Duration::from_millis(12) + Duration::from_nanos(59);

    assert_eq!(
        LineProtocolBuilder::default()
            .measurement("test")
            .tag("tag1", &Option::<&str>::Some("foo"))
            .tag("tag2", &Option::<&str>::None)
            .field("field1", &Option::<i64>::None)
            .field("field2", &Option::<f32>::None)
            .field("field3", &Option::<bool>::None)
            .field("field4", &Option::<&str>::None)
            .build(),
        None,
    );

    assert_eq!(
        LineProtocolBuilder::default()
            .measurement("test")
            .tag("tag1", &Option::<&str>::Some("foo"))
            .tag("tag2", &Option::<&str>::None)
            .field("field1", &Option::<i64>::None)
            .field("field2", &Option::<f32>::None)
            .field("field3", &Option::<bool>::None)
            .field("field4", &Option::<&str>::None)
            .timestamp(&timestamp)
            .build(),
        None,
    );
}
