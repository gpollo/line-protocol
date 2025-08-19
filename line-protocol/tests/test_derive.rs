use std::time::{Duration, SystemTime};

use line_protocol::LineProtocol;

#[test]
fn test_named_struct() {
    #[derive(LineProtocol)]
    #[line_protocol(measurement = "test-named")]
    struct MyDataPoint {
        #[line_protocol(tag)]
        tag1: Option<String>,
        #[line_protocol(tag)]
        tag2: Option<String>,
        #[line_protocol(field)]
        field1: Option<f32>,
        #[line_protocol(field)]
        field2: Option<f32>,
        #[line_protocol(timestamp)]
        timestamp: SystemTime,
    }

    assert_eq!(
        MyDataPoint {
            tag1: Some("foo".to_string()),
            tag2: Some("bar".to_string()),
            field1: Some(1.23),
            field2: Some(4.56),
            timestamp: SystemTime::UNIX_EPOCH + Duration::from_millis(10) + Duration::from_micros(99),
        }
        .to_line_protocol(),
        Some("test-named,tag1=foo,tag2=bar field1=1.23,field2=4.56 10099000".to_string()),
    );

    assert_eq!(
        MyDataPoint {
            tag1: Some("foo".to_string()),
            tag2: None,
            field1: Some(1.23),
            field2: Some(4.56),
            timestamp: SystemTime::UNIX_EPOCH + Duration::from_millis(10) + Duration::from_micros(99),
        }
        .to_line_protocol(),
        Some("test-named,tag1=foo field1=1.23,field2=4.56 10099000".to_string()),
    );

    assert_eq!(
        MyDataPoint {
            tag1: Some("foo".to_string()),
            tag2: Some("bar".to_string()),
            field1: Some(1.23),
            field2: None,
            timestamp: SystemTime::UNIX_EPOCH + Duration::from_millis(10) + Duration::from_micros(99),
        }
        .to_line_protocol(),
        Some("test-named,tag1=foo,tag2=bar field1=1.23 10099000".to_string()),
    );

    assert_eq!(
        MyDataPoint {
            tag1: None,
            tag2: None,
            field1: Some(1.23),
            field2: None,
            timestamp: SystemTime::UNIX_EPOCH + Duration::from_millis(10) + Duration::from_micros(99),
        }
        .to_line_protocol(),
        Some("test-named field1=1.23 10099000".to_string()),
    );

    assert_eq!(
        MyDataPoint {
            tag1: None,
            tag2: None,
            field1: None,
            field2: None,
            timestamp: SystemTime::UNIX_EPOCH + Duration::from_millis(10) + Duration::from_micros(99),
        }
        .to_line_protocol(),
        None,
    );
}

#[test]
fn test_unnamed_struct() {
    #[derive(LineProtocol)]
    #[line_protocol(measurement = "test-unnamed")]
    struct MyDataPoint(
        #[line_protocol(field, rename = "field1")] f32,
        #[line_protocol(field, rename = "field2")] f32,
    );

    assert_eq!(
        MyDataPoint(1.23, 4.56).to_line_protocol(),
        Some("test-unnamed field1=1.23,field2=4.56".to_string()),
    );
}
