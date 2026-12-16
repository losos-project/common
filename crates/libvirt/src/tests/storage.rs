use super::daemon::{auth_none, daemon};
use crate::{Connection, Domain, Encoder, ErrorCode, Pool, Procedure as P, Undefine, Uri, Volume};

fn pool() -> Pool {
    Pool {
        name: "default".into(),
        uuid: *b"fedcba9876543210",
    }
}

pub(super) fn volume() -> Volume {
    Volume {
        pool: "default".into(),
        name: "pm-machine-work.qcow2".into(),
        key: "/var/lib/libvirt/images/pm-machine-work.qcow2".into(),
    }
}

#[test]
fn a_machine_is_defined_and_forgotten_and_its_disk_made_and_deleted() {
    let socket = daemon(
        "storage",
        Box::new(|_, proc, args| {
            if let Some(answer) = auth_none(proc) {
                return answer;
            }
            let mut ret = Encoder::default();
            let is = |procedure: P| proc == procedure.number();
            if is(P::DomainDefineXml) {
                assert_eq!(args.string().unwrap(), "<domain/>");
                Domain {
                    name: "work".into(),
                    uuid: [1; 16],
                    id: -1,
                }
                .encode(&mut ret);
            } else if is(P::DomainUndefineFlags) {
                assert_eq!(Domain::decode(args).unwrap().name, "work");
                assert_eq!(
                    args.u32().unwrap(),
                    Undefine::Nvram.bit() | Undefine::Tpm.bit()
                );
            } else if is(P::StoragePoolLookupByName) {
                assert_eq!(args.string().unwrap(), "default");
                ret.string("default").fixed(&pool().uuid);
            } else if is(P::StoragePoolRefresh) {
                assert_eq!(args.string().unwrap(), "default");
                args.fixed::<16>().unwrap();
                assert_eq!(args.u32().unwrap(), 0);
            } else if is(P::StorageVolCreateXml) {
                assert_eq!(args.string().unwrap(), "default");
                args.fixed::<16>().unwrap();
                assert_eq!(args.string().unwrap(), "<volume/>");
                assert_eq!(args.u32().unwrap(), 0);
                ret.string("default")
                    .string(&volume().name)
                    .string(&volume().key);
            } else if is(P::StorageVolLookupByName) {
                args.string().unwrap();
                args.fixed::<16>().unwrap();
                if args.string().unwrap() == volume().name {
                    ret.string("default")
                        .string(&volume().name)
                        .string(&volume().key);
                } else {
                    return Err((ErrorCode::NoStorageVol.number(), "no such volume"));
                }
            } else if is(P::StorageVolDelete) {
                assert_eq!(Volume::decode(args).unwrap(), volume());
                assert_eq!(args.u32().unwrap(), 0);
            } else {
                panic!("a call nobody expected: {proc}");
            }
            Ok(ret.finish())
        }),
    );
    let connection = Connection::open_at(&socket, Uri::System, false).unwrap();
    let machine = connection.define_domain_xml("<domain/>").unwrap();
    connection
        .undefine_domain(&machine, &[Undefine::Nvram, Undefine::Tpm])
        .unwrap();
    let pool = connection.lookup_pool_by_name("default").unwrap();
    assert_eq!(pool, self::pool());
    let made = connection.create_volume(&pool, "<volume/>").unwrap();
    assert_eq!(made, volume());
    connection.refresh_pool(&pool).unwrap();
    assert_eq!(
        connection
            .lookup_volume_by_name(&pool, &volume().name)
            .unwrap(),
        volume()
    );
    let missing = connection
        .lookup_volume_by_name(&pool, "other")
        .unwrap_err();
    assert!(missing.is(ErrorCode::NoStorageVol));
    connection.delete_volume(&made).unwrap();
}
