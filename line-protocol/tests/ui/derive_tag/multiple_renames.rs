use line_protocol::LineProtocolTag;

#[derive(LineProtocolTag)]
#[line_protocol(case = "snake")]
enum Test {
    FooBar,
    #[line_protocol(rename = "hello_world", rename = "foo")]
    HelloWorld,
}

fn main() {}
