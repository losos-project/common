//! A daemon that serves one connection with a handler.

use std::{
    io::{Read, Write},
    os::unix::net::UnixListener,
    path::PathBuf,
    thread,
};

use crate::{Decoder, Domain, Encoder, Header, Kind, Procedure, Program, Status};

/// What the fake daemon answers a call with: a body, or libvirt's error.
pub(super) type Answer = Result<Vec<u8>, (i32, &'static str)>;
pub(super) type Handler = Box<dyn FnMut(Program, i32, &mut Decoder) -> Answer + Send>;

/// A socket path of this process's own.
pub(super) fn socket_path(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("losos-libvirt-{}-{name}", std::process::id()));
    let _ = std::fs::remove_file(&path);
    path
}

/// The error body libvirt sends: code, domain (`VIR_FROM_REMOTE`), message,
/// level, then seven fields that are absent or zero.
fn error_body(code: i32, message: &str) -> Vec<u8> {
    let mut error = Encoder::default();
    error
        .i32(code)
        .i32(13)
        .optional_string(Some(message))
        .i32(2)
        .u32(0)
        .u32(0)
        .u32(0)
        .u32(0)
        .i32(0)
        .i32(0)
        .u32(0);
    error.finish()
}

/// Serves one connection on a socket of its own with `handler`, until the
/// client hangs up. Returns the socket's path.
pub(super) fn daemon(name: &str, mut handler: Handler) -> PathBuf {
    let path = socket_path(name);
    let listener = UnixListener::bind(&path).unwrap();
    thread::spawn(move || {
        let (mut socket, _) = listener.accept().unwrap();
        loop {
            let mut length = [0; 4];
            if socket.read_exact(&mut length).is_err() {
                return;
            }
            let mut packet = vec![0; usize::try_from(u32::from_be_bytes(length)).unwrap() - 4];
            socket.read_exact(&mut packet).unwrap();
            let mut call = Decoder::new(&packet);
            let header = Header::read(&mut call).unwrap();
            assert_eq!(
                (header.version, header.kind, header.status),
                (1, Kind::Call.number(), Status::Ok.number())
            );
            let program = if header.program == Program::Qemu.number() {
                Program::Qemu
            } else {
                Program::Remote
            };
            let (status, body) = match handler(program, header.procedure, &mut call) {
                Ok(body) => (Status::Ok, body),
                Err((code, message)) => (Status::Error, error_body(code, message)),
            };
            let reply = Header {
                kind: Kind::Reply.number(),
                status: status.number(),
                ..header
            };
            socket.write_all(&reply.frame(&body).unwrap()).unwrap();
        }
    });
    path
}

/// The machine the session tests talk about.
pub(super) fn work() -> Domain {
    Domain {
        name: "work".into(),
        uuid: *b"0123456789abcdef",
        id: -1,
    }
}

/// The answers every connection starts with: no authentication wanted, and
/// the open.
pub(super) fn auth_none(procedure: i32) -> Option<Answer> {
    if procedure == Procedure::AuthList.number() {
        let mut types = Encoder::default();
        types.u32(1).u32(crate::AuthType::None.number());
        Some(Ok(types.finish()))
    } else if procedure == Procedure::ConnectOpen.number() {
        Some(Ok(Vec::new()))
    } else {
        None
    }
}
