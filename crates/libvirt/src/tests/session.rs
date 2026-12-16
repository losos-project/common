use super::daemon::{auth_none, daemon, work};
use crate::{Connection, Domain, Encoder, ErrorCode, Procedure as P, StartFlag, Uri};

#[test]
fn a_session() {
    let socket = daemon(
        "session",
        Box::new(|_, proc, args| {
            if let Some(answer) = auth_none(proc) {
                if proc == P::ConnectOpen.number() {
                    assert_eq!(
                        args.optional_string().unwrap().as_deref(),
                        Some(Uri::System.text())
                    );
                    assert_eq!(args.u32().unwrap(), 1);
                }
                return answer;
            }
            let mut ret = Encoder::default();
            let is = |procedure: P| proc == procedure.number();
            if is(P::ConnectListAllDomains) {
                assert_eq!((args.i32().unwrap(), args.u32().unwrap()), (1, 0));
                ret.u32(2);
                work().encode(&mut ret);
                Domain {
                    name: "näme".into(),
                    uuid: [7; 16],
                    id: 3,
                }
                .encode(&mut ret);
                ret.u32(2);
            } else if is(P::DomainLookupByName) {
                assert_eq!(args.string().unwrap(), "work");
                work().encode(&mut ret);
            } else if is(P::DomainGetState) {
                assert_eq!(Domain::decode(args).unwrap(), work());
                ret.i32(5).i32(1);
            } else if is(P::DomainGetXmlDesc) {
                assert_eq!(Domain::decode(args).unwrap(), work());
                ret.string("<domain/>");
            } else if is(P::DomainIsActive) {
                ret.i32(0);
            } else if is(P::DomainCreate) || is(P::DomainShutdown) || is(P::DomainDestroy) {
                assert_eq!(Domain::decode(args).unwrap(), work());
            } else if is(P::QemuDomainAgentCommand) {
                Domain::decode(args).unwrap();
                assert_eq!(args.string().unwrap(), r#"{"execute":"guest-ping"}"#);
                assert_eq!((args.i32().unwrap(), args.u32().unwrap()), (5, 0));
                ret.optional_string(Some(r#"{"return":{}}"#));
            } else {
                panic!("a call nobody expected: {proc}");
            }
            Ok(ret.finish())
        }),
    );
    let connection = Connection::open_at(&socket, Uri::System, true).unwrap();

    let domains = connection.list_all_domains().unwrap();
    assert_eq!(domains.len(), 2);
    assert_eq!(domains[1].name, "näme");
    assert_eq!(domains[1].id, 3);
    assert_eq!(connection.lookup_domain_by_name("work").unwrap(), work());
    assert_eq!(connection.domain_state(&work()).unwrap(), (5, 1));
    assert_eq!(connection.domain_xml(&work()).unwrap(), "<domain/>");
    assert!(!connection.domain_is_active(&work()).unwrap());
    connection.domain_create(&work()).unwrap();
    connection.domain_shutdown(&work()).unwrap();
    connection.domain_destroy(&work()).unwrap();
    assert_eq!(
        connection
            .qemu_agent_command(&work(), r#"{"execute":"guest-ping"}"#, 5)
            .unwrap()
            .as_deref(),
        Some(r#"{"return":{}}"#)
    );
}

#[test]
fn a_machine_is_made_from_its_xml() {
    let socket = daemon(
        "transient",
        Box::new(|_, proc, args| {
            if let Some(answer) = auth_none(proc) {
                return answer;
            }
            assert_eq!(proc, P::DomainCreateXml.number());
            assert_eq!(args.string().unwrap(), "<domain/>");
            assert_eq!(args.u32().unwrap(), 2);
            let mut ret = Encoder::default();
            Domain {
                name: "app".into(),
                uuid: [1; 16],
                id: 7,
            }
            .encode(&mut ret);
            Ok(ret.finish())
        }),
    );
    let connection = Connection::open_at(&socket, Uri::System, false).unwrap();
    let machine = connection
        .domain_create_xml("<domain/>", &[StartFlag::AutoDestroy])
        .unwrap();
    assert_eq!((machine.name.as_str(), machine.id), ("app", 7));
}

#[test]
fn libvirts_errors_come_with_their_number() {
    let socket = daemon(
        "error",
        Box::new(|_, proc, _| {
            auth_none(proc).unwrap_or(Err((
                ErrorCode::NoDomain.number(),
                "Domain not found: no domain with matching name 'nope'",
            )))
        }),
    );
    let connection = Connection::open_at(&socket, Uri::System, false).unwrap();
    let error = connection.lookup_domain_by_name("nope").unwrap_err();
    assert!(error.is(ErrorCode::NoDomain));
    assert_eq!(
        error.message(),
        "Domain not found: no domain with matching name 'nope'"
    );
    // An error is an answer: the connection is still good.
    assert_eq!(
        connection
            .lookup_domain_by_name("nope")
            .unwrap_err()
            .to_string(),
        error.to_string()
    );
}
