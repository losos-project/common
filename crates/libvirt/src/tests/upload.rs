use std::{
    io::{Cursor, Read, Write},
    os::unix::net::UnixListener,
    sync::mpsc,
    thread,
};

use super::{
    daemon::{auth_none, socket_path},
    storage::volume,
};
use crate::{
    Connection, Decoder, Encoder, Header, Kind, Procedure as P, Sparse, Status, Uri, Volume,
};

/// What the daemon below saw of an upload.
#[derive(Debug, Eq, PartialEq)]
enum Seen {
    Data(Vec<u8>),
    Hole(i64),
    End,
}

fn read_message(socket: &mut impl Read) -> (Header, Vec<u8>) {
    let mut length = [0; 4];
    socket.read_exact(&mut length).unwrap();
    let mut packet = vec![0; usize::try_from(u32::from_be_bytes(length)).unwrap() - 4];
    socket.read_exact(&mut packet).unwrap();
    let mut decoder = Decoder::new(&packet);
    let header = Header::read(&mut decoder).unwrap();
    (header, decoder.rest().to_vec())
}

/// A daemon that takes one upload and reports each message of its stream.
fn uploading_daemon(refuse: bool) -> (std::path::PathBuf, mpsc::Receiver<Seen>) {
    let path = socket_path(if refuse { "upload-refused" } else { "upload" });
    let listener = UnixListener::bind(&path).unwrap();
    let (seen, report) = mpsc::channel();
    thread::spawn(move || {
        let (mut socket, _) = listener.accept().unwrap();
        loop {
            let (header, body) = read_message(&mut socket);
            let reply = Header {
                kind: Kind::Reply.number(),
                ..header
            };
            if let Some(answer) = auth_none(header.procedure) {
                socket
                    .write_all(&reply.frame(&answer.unwrap()).unwrap())
                    .unwrap();
                continue;
            }
            assert_eq!(header.procedure, P::StorageVolUpload.number());
            let mut args = Decoder::new(&body);
            assert_eq!(Volume::decode(&mut args).unwrap(), volume());
            assert_eq!((args.u32().unwrap(), args.u32().unwrap()), (0, 0));
            assert_eq!((args.u32().unwrap(), args.u32().unwrap()), (0, 0));
            assert_eq!(args.u32().unwrap(), Sparse::Yes.bit());
            if refuse {
                let error = Header {
                    status: Status::Error.number(),
                    ..reply
                };
                let mut body = Encoder::default();
                body.i32(1).i32(13).optional_string(Some("no space")).i32(2);
                for _ in 0..4 {
                    body.u32(0);
                }
                body.i32(0).i32(0).u32(0);
                socket
                    .write_all(&error.frame(&body.finish()).unwrap())
                    .unwrap();
                return;
            }
            socket.write_all(&reply.frame(&[]).unwrap()).unwrap();
            loop {
                let (piece, body) = read_message(&mut socket);
                if piece.kind == Kind::StreamHole.number() {
                    let mut hole = Decoder::new(&body);
                    let length =
                        (i64::from(hole.i32().unwrap()) << 32) | i64::from(hole.u32().unwrap());
                    seen.send(Seen::Hole(length)).unwrap();
                } else if piece.status == Status::Ok.number() {
                    seen.send(Seen::End).unwrap();
                    let done = Header {
                        kind: Kind::Stream.number(),
                        ..reply
                    };
                    socket.write_all(&done.frame(&[]).unwrap()).unwrap();
                    return;
                } else {
                    seen.send(Seen::Data(body)).unwrap();
                }
            }
        }
    });
    (path, report)
}

#[test]
fn zeros_go_as_a_hole_and_the_rest_as_data() {
    let (socket, seen) = uploading_daemon(false);
    let connection = Connection::open_at(&socket, Uri::System, false).unwrap();
    let mut image = vec![7_u8; 10];
    image.extend(vec![0; 3 * 65_536]);
    image.extend([9, 9]);
    connection
        .upload_volume(&volume(), &mut Cursor::new(image), Sparse::Yes)
        .unwrap();
    let seen: Vec<Seen> = seen.try_iter().collect();
    assert_eq!(seen.len(), 4, "{seen:?}");
    assert_eq!(seen[0], Seen::Data([vec![7; 10], vec![0; 65_526]].concat()));
    assert_eq!(seen[1], Seen::Hole(2 * 65_536));
    assert_eq!(
        seen[2],
        Seen::Data([0; 10].into_iter().chain([9, 9]).collect())
    );
    assert_eq!(seen[3], Seen::End);
}

#[test]
fn a_daemon_that_refuses_the_upload_says_why() {
    let (socket, _seen) = uploading_daemon(true);
    let connection = Connection::open_at(&socket, Uri::System, false).unwrap();
    let error = connection
        .upload_volume(&volume(), &mut Cursor::new(vec![1, 2, 3]), Sparse::Yes)
        .unwrap_err();
    assert_eq!(error.message(), "no space");
}
