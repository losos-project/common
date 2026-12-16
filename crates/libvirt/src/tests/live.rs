//! Against the libvirtd of the machine running the tests.

use crate::{Connection, ErrorCode, StartFlag};

/// A name nobody has is the check that the whole path works, from the socket
/// to the error number; the rest lists whatever there is and reads it back.
#[test]
#[ignore = "needs libvirtd"]
fn against_libvirtd() {
    let connection = Connection::open(true).unwrap();
    for domain in connection.list_all_domains().unwrap() {
        let again = connection.lookup_domain_by_name(&domain.name).unwrap();
        assert_eq!(again.uuid, domain.uuid);
        let (state, _reason) = connection.domain_state(&again).unwrap();
        assert!(state <= 7);
        assert!(
            connection
                .domain_xml(&again)
                .unwrap()
                .starts_with("<domain")
        );
        assert_eq!(
            connection.domain_is_active(&again).unwrap(),
            state == 1 || state == 3
        );
    }
    let error = connection
        .lookup_domain_by_name("no-such-machine")
        .unwrap_err();
    assert!(error.is(ErrorCode::NoDomain));
}

/// Starts a machine from XML alone and sees it vanish: nothing defines it,
/// so once it is off libvirt does not know it. Software emulation, no disk.
#[test]
#[ignore = "needs libvirtd and QEMU"]
fn runs_a_machine_that_is_not_defined() {
    let name = format!("losos-libvirt-test-{}", std::process::id());
    let xml = format!(
        "<domain type='qemu'><name>{name}</name><memory unit='MiB'>64</memory>\
         <os><type arch='x86_64' machine='q35'>hvm</type></os></domain>"
    );
    let connection = Connection::open(false).unwrap();
    let machine = connection
        .domain_create_xml(&xml, &[StartFlag::AutoDestroy])
        .unwrap();
    assert_eq!(machine.name, name);
    assert!(machine.id >= 0);
    assert!(connection.domain_is_active(&machine).unwrap());
    connection.domain_destroy(&machine).unwrap();
    let error = connection.lookup_domain_by_name(&name).unwrap_err();
    assert!(error.is(ErrorCode::NoDomain));
}
