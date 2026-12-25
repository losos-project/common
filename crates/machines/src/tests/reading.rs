use super::definition;
use crate::{Error, Machine};

#[test]
fn a_definition_says_whose_machine_it_is() {
    let notes = "<pm:label>black</pm:label><pm:person>alice</pm:person>\
                 <pm:template name='losos-boxes' digest='00'/><pm:service>true</pm:service>";
    let machine = Machine::read(&definition("agent-alice", 4200, notes), true).unwrap();
    assert_eq!(
        machine,
        Machine {
            name: "agent-alice".into(),
            uuid: "6f0c2f0e-6a5b-4f0e-8a51-2b5d3f1c9a77".into(),
            running: true,
            cid: Some(4200),
            person: Some("alice".into()),
            label: Some("black".into()),
            template: Some("losos-boxes".into()),
            service: true,
        }
    );
}

#[test]
fn the_prefix_of_the_namespace_does_not_matter() {
    let notes = "<pm:person>alice</pm:person>";
    let renamed = definition("a", 5, notes)
        .replace("pm:", "m:")
        .replace("xmlns:pm", "xmlns:m");
    let machine = Machine::read(&renamed, true).unwrap();
    assert_eq!(machine.person.as_deref(), Some("alice"));
}

#[test]
fn another_programs_notes_are_not_ours() {
    let machine = Machine::read(&definition("work", 5, ""), true).unwrap();
    assert_eq!(machine.person, None);
    assert_eq!(machine.label, None);
    assert!(!machine.service);
}

#[test]
fn a_machine_that_is_off_has_no_address() {
    let machine = Machine::read(&definition("work", 5, ""), false).unwrap();
    assert_eq!(machine.cid, None);
}

#[test]
fn what_is_not_a_definition_is_refused() {
    for broken in [
        "",
        "<domain>",
        "<domain><name>work</name></domain>",
        "<domain><name> </name><uuid>1</uuid></domain>",
    ] {
        assert!(matches!(
            Machine::read(broken, true),
            Err(Error::Definition(_))
        ));
    }
}
