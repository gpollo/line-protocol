use std::time::SystemTime;

use line_protocol::LineProtocol;

#[derive(LineProtocol)]
struct Test {
    #[line_protocol(tag)]
    example_tag: String,
    #[line_protocol(field)]
    example_field: f32,
    #[line_protocol(timestamp)]
    example_timestamp: SystemTime,
}

fn main() {}
