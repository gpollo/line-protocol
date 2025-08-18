use line_protocol::LineProtocolTag;

#[test]
#[allow(dead_code)]
fn test_variant_named() {
    #[derive(LineProtocolTag)]
    enum MyTag {
        FooBar { a: f32 },
        HelloWorld { a: f32, b: f32 },
    }

    let mut output = String::new();
    MyTag::FooBar { a: 0.0 }.write_key_value_with_comma(&mut output, "test");
    assert_eq!(output, ",test=foo-bar");

    let mut output = String::new();
    MyTag::HelloWorld { a: 0.0, b: 0.0 }.write_key_value_with_comma(&mut output, "test");
    assert_eq!(output, ",test=hello-world");
}

#[test]
#[allow(dead_code)]
fn test_variant_unnamed() {
    #[derive(LineProtocolTag)]
    enum MyTag {
        FooBar(f32),
        HelloWorld(f32, f32),
    }

    let mut output = String::new();
    MyTag::FooBar(0.0).write_key_value_with_comma(&mut output, "test");
    assert_eq!(output, ",test=foo-bar");

    let mut output = String::new();
    MyTag::HelloWorld(0.0, 0.0).write_key_value_with_comma(&mut output, "test");
    assert_eq!(output, ",test=hello-world");
}

#[test]
fn test_variant_unit() {
    #[derive(LineProtocolTag)]
    enum MyTag {
        FooBar,
        HelloWorld,
    }

    let mut output = String::new();
    MyTag::FooBar.write_key_value_with_comma(&mut output, "test");
    assert_eq!(output, ",test=foo-bar");

    let mut output = String::new();
    MyTag::HelloWorld.write_key_value_with_comma(&mut output, "test");
    assert_eq!(output, ",test=hello-world");
}

#[test]
fn test_case_kebab() {
    #[derive(LineProtocolTag)]
    #[line_protocol(case = "kebab")]
    enum MyTag {
        FooBar,
        HelloWorld,
    }

    let mut output = String::new();
    MyTag::FooBar.write_key_value_with_comma(&mut output, "test");
    assert_eq!(output, ",test=foo-bar");

    let mut output = String::new();
    MyTag::HelloWorld.write_key_value_with_comma(&mut output, "test");
    assert_eq!(output, ",test=hello-world");
}

#[test]
fn test_case_pascal() {
    #[derive(LineProtocolTag)]
    #[line_protocol(case = "pascal")]
    enum MyTag {
        FooBar,
        HelloWorld,
    }

    let mut output = String::new();
    MyTag::FooBar.write_key_value_with_comma(&mut output, "test");
    assert_eq!(output, ",test=FooBar");

    let mut output = String::new();
    MyTag::HelloWorld.write_key_value_with_comma(&mut output, "test");
    assert_eq!(output, ",test=HelloWorld");
}

#[test]
fn test_case_snake() {
    #[derive(LineProtocolTag)]
    #[line_protocol(case = "snake")]
    enum MyTag {
        FooBar,
        HelloWorld,
    }

    let mut output = String::new();
    MyTag::FooBar.write_key_value_with_comma(&mut output, "test");
    assert_eq!(output, ",test=foo_bar");

    let mut output = String::new();
    MyTag::HelloWorld.write_key_value_with_comma(&mut output, "test");
    assert_eq!(output, ",test=hello_world");
}

#[test]
fn test_case_with_rename() {
    #[derive(LineProtocolTag)]
    #[line_protocol(case = "pascal")]
    enum MyTag {
        FooBar,
        #[line_protocol(rename = "HelloWorldExtra")]
        HelloWorld,
    }

    let mut output = String::new();
    MyTag::FooBar.write_key_value_with_comma(&mut output, "test");
    assert_eq!(output, ",test=FooBar");

    let mut output = String::new();
    MyTag::HelloWorld.write_key_value_with_comma(&mut output, "test");
    assert_eq!(output, ",test=HelloWorldExtra");
}
