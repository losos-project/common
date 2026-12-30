//! A libvirt daemon for one connection that has the machines it is given.

use std::{
    fs,
    io::{Read, Write},
    os::unix::net::{UnixListener, UnixStream},
    path::PathBuf,
    thread,
};

use losos_libvirt::{Connection, Decoder, Domain, Encoder, Header, Kind, Procedure, Status, Uri};

use crate::{Kept, Machines, Record};

/// Where `test` keeps its files.
pub(super) fn place(test: &str) -> PathBuf {
    std::env::temp_dir().join(format!("losos-machines-{}-{test}", std::process::id()))
}

/// That folder, made empty.
pub(super) fn folder(test: &str) -> PathBuf {
    let folder = place(test);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    folder
}

/// What libvirt has: a name, whether it runs, and its definition, which is
/// none for a machine that goes away between the list and the question.
pub(super) type Has = (&'static str, bool, Option<String>);

/// The machines of a computer whose libvirt has `domains`, and whose
/// records are in `test`'s folder.
pub(super) fn machines(test: &str, domains: Vec<Has>) -> Machines {
    let folder = folder(test);
    let socket = folder.join("libvirt-sock");
    let listener = UnixListener::bind(&socket).unwrap();
    thread::spawn(move || serve(&listener.accept().unwrap().0, &domains));
    let libvirt = Connection::open_at(&socket, Uri::System, true).unwrap();
    Machines::with(
        Some(libvirt),
        Record::under(&folder),
        Kept::under(&folder.join("kept")),
    )
}

fn serve(mut socket: &UnixStream, domains: &[Has]) {
    let mut length = [0; 4];
    while socket.read_exact(&mut length).is_ok() {
        let mut packet = vec![0; usize::try_from(u32::from_be_bytes(length)).unwrap() - 4];
        socket.read_exact(&mut packet).unwrap();
        let mut call = Decoder::new(&packet);
        let header = Header::read(&mut call).unwrap();
        let (status, body) = answer(header.procedure, &mut call, domains);
        let reply = Header {
            kind: Kind::Reply.number(),
            status: status.number(),
            ..header
        };
        socket.write_all(&reply.frame(&body).unwrap()).unwrap();
    }
}

fn answer(procedure: i32, call: &mut Decoder, domains: &[Has]) -> (Status, Vec<u8>) {
    let mut ret = Encoder::default();
    let is = |asked: Procedure| procedure == asked.number();
    if is(Procedure::AuthList) {
        ret.u32(0);
    } else if is(Procedure::ConnectListAllDomains) {
        ret.u32(u32::try_from(domains.len()).unwrap());
        for (name, runs, _) in domains {
            Domain {
                name: (*name).into(),
                uuid: [7; 16],
                id: if *runs { 1 } else { -1 },
            }
            .encode(&mut ret);
        }
    } else if is(Procedure::DomainGetXmlDesc) {
        let asked = Domain::decode(call).unwrap().name;
        let (_, _, definition) = domains.iter().find(|(name, ..)| *name == asked).unwrap();
        let Some(definition) = definition else {
            // VIR_ERR_NO_DOMAIN, from the QEMU driver.
            ret.i32(42)
                .i32(10)
                .optional_string(Some("Domain not found"));
            return (Status::Error, ret.finish());
        };
        ret.string(definition);
    } else {
        assert!(is(Procedure::ConnectOpen), "nobody expected {procedure}");
    }
    (Status::Ok, ret.finish())
}
