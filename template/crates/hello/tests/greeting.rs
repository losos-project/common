use hello::Greeting;

#[test]
fn a_greeting_names_the_person() {
    assert_eq!(Greeting::new("Ada").text(), "Hello, Ada!");
}
