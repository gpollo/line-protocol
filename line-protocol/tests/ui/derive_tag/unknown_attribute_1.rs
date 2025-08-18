use line_protocol::LineProtocolTag;

#[derive(LineProtocolTag)]
#[line_protocol(case = "snake", bar)]
enum Test {
    FooBar,
    #[line_protocol(rename = "hello_world")]
    HelloWorld,
}

fn main() {}
