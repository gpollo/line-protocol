#[test]
fn test_ui() {
    let tests = trybuild::TestCases::new();
    tests.compile_fail("tests/ui/derive/*.rs");
    tests.compile_fail("tests/ui/derive_tag/*.rs");
}
