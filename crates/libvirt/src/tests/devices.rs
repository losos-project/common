use std::net::IpAddr;

use super::daemon::{auth_none, daemon, work};
use crate::{AddressSource, Affect, Connection, Domain, Encoder, ErrorCode, Procedure as P, Uri};

#[test]
fn devices_come_and_go() {
    let socket = daemon(
        "devices",
        Box::new(|_, proc, args| {
            if let Some(answer) = auth_none(proc) {
                return answer;
            }
            assert_eq!(Domain::decode(args).unwrap(), work());
            assert_eq!(args.string().unwrap(), "<hostdev/>");
            assert_eq!(args.u32().unwrap(), 1);
            if proc == P::DomainAttachDeviceFlags.number() {
                return Ok(Vec::new());
            }
            assert_eq!(proc, P::DomainDetachDeviceFlags.number());
            Err((99, "host usb device 001.002 not found"))
        }),
    );
    let connection = Connection::open_at(&socket, Uri::System, false).unwrap();
    connection
        .attach_device(&work(), "<hostdev/>", Affect::Live)
        .unwrap();
    let gone = connection
        .detach_device(&work(), "<hostdev/>", Affect::Live)
        .unwrap_err();
    assert!(gone.is(ErrorCode::DeviceMissing));
}

#[test]
fn addresses_of_every_card() {
    let socket = daemon(
        "addresses",
        Box::new(|_, proc, args| {
            if let Some(answer) = auth_none(proc) {
                return answer;
            }
            assert_eq!(proc, P::DomainInterfaceAddresses.number());
            assert_eq!(Domain::decode(args).unwrap(), work());
            assert_eq!((args.u32().unwrap(), args.u32().unwrap()), (0, 0));
            let mut ret = Encoder::default();
            ret.u32(2);
            ret.string("vnet0")
                .optional_string(Some("52:54:00:00:00:01"))
                .u32(2);
            ret.i32(1).string("fd00::5").u32(64);
            ret.i32(0).string("192.168.122.5").u32(24);
            ret.string("vnet1").optional_string(None).u32(1);
            ret.i32(0).string("not an address").u32(24);
            Ok(ret.finish())
        }),
    );
    let connection = Connection::open_at(&socket, Uri::System, true).unwrap();
    let expected: Vec<IpAddr> = ["fd00::5", "192.168.122.5"]
        .iter()
        .map(|address| address.parse().unwrap())
        .collect();
    assert_eq!(
        connection
            .domain_addresses(&work(), AddressSource::Lease)
            .unwrap(),
        expected
    );
}
