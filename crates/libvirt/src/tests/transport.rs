use std::{
    io::{Read, Write},
    os::unix::net::UnixListener,
    thread,
};

use super::daemon::{auth_none, daemon, socket_path};
use crate::{
    AuthType, Connection, Decoder, Encoder, Error, Header, Kind, Procedure, Program, Status, Uri,
};

#[test]
fn polkit_is_asked_when_the_daemon_wants_it() {
    let mut asked = false;
    let socket = daemon(
        "polkit",
        Box::new(move |_, proc, _| {
            let mut ret = Encoder::default();
            if proc == Procedure::AuthList.number() {
                ret.u32(1).u32(AuthType::Polkit.number());
            } else if proc == Procedure::AuthPolkit.number() {
                asked = true;
                ret.i32(1);
            } else {
                assert!(asked, "opened before polkit was asked");
            }
            Ok(ret.finish())
        }),
    );
    Connection::open_at(&socket, Uri::System, false).unwrap();
}

#[test]
fn authentication_this_cannot_give_is_refused() {
    let socket = daemon(
        "sasl",
        Box::new(|_, proc, _| {
            assert_eq!(proc, Procedure::AuthList.number());
            let mut types = Encoder::default();
            types.u32(1).u32(1);
            Ok(types.finish())
        }),
    );
    assert!(matches!(
        Connection::open_at(&socket, Uri::System, false),
        Err(Error::Auth(_))
    ));
}

#[test]
fn no_daemon_is_an_io_error() {
    let missing = std::env::temp_dir().join("losos-libvirt-no-such-socket");
    assert!(matches!(
        Connection::open_at(&missing, Uri::System, true),
        Err(Error::Io(_))
    ));
}

/// A daemon that sends a keepalive and an event before the reply, and then
/// a reply to a call nobody made.
#[test]
fn messages_that_are_not_the_reply_are_skipped() {
    let path = socket_path("noise");
    let listener = UnixListener::bind(&path).unwrap();
    thread::spawn(move || {
        let (mut socket, _) = listener.accept().unwrap();
        for (procedure, body) in [
            (Procedure::AuthList, vec![0, 0, 0, 0]),
            (Procedure::ConnectOpen, vec![]),
        ] {
            let mut length = [0; 4];
            socket.read_exact(&mut length).unwrap();
            let mut packet = vec![0; usize::try_from(u32::from_be_bytes(length)).unwrap() - 4];
            socket.read_exact(&mut packet).unwrap();
            let serial = Header::read(&mut Decoder::new(&packet)).unwrap().serial;
            let mut socket = &socket;
            let mut frame = |kind: u32, program: u32, proc: i32, serial: u32, body: &[u8]| {
                let header = Header {
                    program,
                    version: 1,
                    procedure: proc,
                    kind,
                    serial,
                    status: Status::Ok.number(),
                };
                socket.write_all(&header.frame(body).unwrap()).unwrap();
            };
            frame(Kind::Call.number(), 0x6b65_6570, 1, 99, &[]);
            frame(2, Program::Remote.number(), 340, 0, &[0, 0, 0, 1]);
            let number = procedure.number();
            frame(1, Program::Remote.number(), number, serial + 100, &[]);
            frame(1, Program::Remote.number(), number, serial, &body);
        }
    });
    Connection::open_at(&path, Uri::System, true).unwrap();
}

#[test]
fn a_daemon_that_hangs_up_leaves_a_connection_that_fails() {
    let socket = daemon(
        "hangup",
        Box::new(|_, proc, _| auth_none(proc).unwrap_or(Err((1, "x")))),
    );
    let connection = Connection::open_at(&socket, Uri::System, true).unwrap();
    connection.hang_up().unwrap();
    assert!(matches!(connection.list_all_domains(), Err(Error::Io(_))));
    assert!(matches!(
        connection.list_all_domains(),
        Err(Error::Protocol(_))
    ));
}

#[test]
fn an_absurd_length_is_refused_before_it_is_allocated() {
    let path = socket_path("huge");
    let listener = UnixListener::bind(&path).unwrap();
    thread::spawn(move || {
        let (mut socket, _) = listener.accept().unwrap();
        let mut sink = [0; 64];
        let _ = socket.read(&mut sink);
        socket.write_all(&u32::MAX.to_be_bytes()).unwrap();
        // Keep the socket open until the client has read the length.
        let _ = socket.read(&mut sink);
    });
    assert!(matches!(
        Connection::open_at(&path, Uri::System, true),
        Err(Error::Protocol(_))
    ));
}
