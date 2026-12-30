use std::fs;

use super::{
    daemon::{folder, machines, place},
    definition,
};
use crate::{Error, Kept, Machines, Record};

#[test]
fn the_machine_at_an_address() {
    let machines = machines(
        "address",
        vec![
            ("work", true, Some(definition("work", 5, ""))),
            ("off", false, Some(definition("off", 6, ""))),
            ("gone", true, None),
        ],
    );
    assert_eq!(machines.at(5).unwrap().unwrap().name, "work");
    // Its definition still has an address, which another machine may get.
    assert_eq!(machines.at(6).unwrap(), None);
    assert_eq!(machines.at(50).unwrap(), None);
    let all: Vec<_> = machines.all().unwrap();
    assert_eq!(all.len(), 2);
    assert!(!machines.named("off").unwrap().unwrap().running);
    assert_eq!(machines.named("nobody").unwrap(), None);
}

#[test]
fn a_machine_with_a_unit_of_its_own_is_one_too() {
    let machines = machines("unit", vec![]);
    let record = place("unit").join("sys-portal.xml");
    fs::write(&record, definition("sys-portal", 4104, "")).unwrap();
    assert_eq!(machines.at(4104).unwrap().unwrap().name, "sys-portal");
    fs::remove_file(&record).unwrap();
    assert_eq!(machines.at(4104).unwrap(), None);
}

#[test]
fn nobody_is_let_in_on_a_guess() {
    let libvirts = definition("impostor", 4104, "<pm:person>mallory</pm:person>");
    let machines = machines("guess", vec![("impostor", true, Some(libvirts))]);
    let record = place("guess").join("sys-portal.xml");
    fs::write(&record, definition("sys-portal", 4104, "")).unwrap();
    assert!(matches!(machines.at(4104), Err(Error::Ambiguous(4104))));
    // A record that is not a definition says nothing of any address.
    fs::write(&record, "not one").unwrap();
    assert!(matches!(machines.at(4104), Err(Error::Definition(_))));
}

#[test]
fn a_computer_without_records_has_none() {
    let folder = folder("none");
    let record = Record::under(&folder.join("missing"));
    assert_eq!(record.definitions().unwrap(), Vec::<String>::new());
}

#[test]
fn what_the_keeper_took_over_is_there_once() {
    let libvirts = definition("work", 5, "<pm:label>red</pm:label>");
    let machines = machines("kept", vec![("work", false, Some(libvirts))]);
    let kept = place("kept").join("kept");
    for name in ["work", "a name"] {
        fs::create_dir_all(kept.join(name)).unwrap();
        fs::write(kept.join(name).join("machine.xml"), definition(name, 5, "")).unwrap();
    }
    // One that is being made has no definition yet.
    fs::create_dir_all(kept.join("half")).unwrap();
    let all = machines.all().unwrap();
    let names: Vec<_> = all.iter().map(|one| (&*one.name, one.running)).collect();
    assert_eq!(names, [("a name", false), ("work", false)]);
    assert_eq!(all[1].label, None);
    assert_eq!(machines.at(5).unwrap(), None);
    fs::write(place("kept").join("work.xml"), definition("work", 5, "")).unwrap();
    assert_eq!(machines.all().unwrap().len(), 2);
    assert!(machines.named("work").unwrap().unwrap().running);
}

#[test]
fn a_computer_without_libvirt_has_the_rest() {
    let folder = folder("without");
    let kept = Kept::under(&folder);
    let machines = Machines::with(None, Record::under(&folder), kept.clone());
    assert_eq!(machines.all().unwrap(), []);
    assert!(matches!(machines.start("work"), Err(Error::NoMachine(_))));
    for name in ["", "..", "a/b"] {
        assert!(!kept.has(name) && kept.definition(name).unwrap().is_none());
    }
}
