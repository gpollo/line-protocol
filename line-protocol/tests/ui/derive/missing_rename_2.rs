use std::time::SystemTime;

use line_protocol::LineProtocol;

#[derive(LineProtocol)]
#[line_protocol(measurement = "foo")]
struct Test(
    #[line_protocol(tag, rename = "example_tag")]
    String,
    #[line_protocol(field)]
    f32,
    #[line_protocol(timestamp)]
    SystemTime,
);

fn main() {}
