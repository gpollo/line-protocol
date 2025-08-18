use line_protocol::LineProtocolTag;

#[derive(LineProtocolTag)]
#[line_protocol(case = "foo")]
enum Test {
    FooBar,
    #[line_protocol(rename = "hello_world")]
    HelloWorld,
}

fn main() {}
