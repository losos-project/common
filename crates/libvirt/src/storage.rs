//! Storage pools and the volumes in them: where a machine's disk, its
//! template and its CDs live, so that libvirt's own user owns them.

use crate::{Connection, Decoder, Encoder, Procedure, Result};

/// `remote_nonnull_storage_pool`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Pool {
    /// The pool's name.
    pub name: String,
    /// Its UUID.
    pub uuid: [u8; 16],
}

/// `remote_nonnull_storage_vol`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Volume {
    /// The name of the pool it is in.
    pub pool: String,
    /// Its name in the pool.
    pub name: String,
    /// Its key, which libvirt makes up and which names it everywhere.
    pub key: String,
}

impl Pool {
    fn decode(from: &mut Decoder) -> Result<Pool> {
        Ok(Pool {
            name: from.string()?,
            uuid: from.fixed()?,
        })
    }

    fn encode(&self, to: &mut Encoder) {
        to.string(&self.name).fixed(&self.uuid);
    }
}

impl Volume {
    pub(crate) fn decode(from: &mut Decoder) -> Result<Volume> {
        Ok(Volume {
            pool: from.string()?,
            name: from.string()?,
            key: from.string()?,
        })
    }

    pub(crate) fn encode(&self, to: &mut Encoder) {
        to.string(&self.pool).string(&self.name).string(&self.key);
    }
}

impl Connection {
    /// `virStoragePoolLookupByName`.
    ///
    /// # Errors
    /// The socket, or what the daemon says.
    pub fn lookup_pool_by_name(&self, name: &str) -> Result<Pool> {
        let mut args = Encoder::default();
        args.string(name);
        let reply = self.call(Procedure::StoragePoolLookupByName, args)?;
        Pool::decode(&mut Decoder::new(&reply))
    }

    /// `virStoragePoolRefresh`: makes libvirt look at the pool again, which
    /// is how it learns the size and format of a volume that was uploaded.
    ///
    /// # Errors
    /// The socket, or what the daemon says.
    pub fn refresh_pool(&self, pool: &Pool) -> Result<()> {
        let mut args = Encoder::default();
        pool.encode(&mut args);
        args.u32(0);
        self.call(Procedure::StoragePoolRefresh, args).map(drop)
    }

    /// `virStorageVolCreateXML`: makes a volume in `pool` from its XML.
    ///
    /// # Errors
    /// The socket, or what the daemon says.
    pub fn create_volume(&self, pool: &Pool, xml: &str) -> Result<Volume> {
        // remote_storage_vol_create_xml_args { pool; xml; unsigned int flags; }
        let mut args = Encoder::default();
        pool.encode(&mut args);
        args.string(xml).u32(0);
        let reply = self.call(Procedure::StorageVolCreateXml, args)?;
        Volume::decode(&mut Decoder::new(&reply))
    }

    /// `virStorageVolLookupByName`.
    ///
    /// # Errors
    /// The socket, or what the daemon says: `NoStorageVol` for no such one.
    pub fn lookup_volume_by_name(&self, pool: &Pool, name: &str) -> Result<Volume> {
        let mut args = Encoder::default();
        pool.encode(&mut args);
        args.string(name);
        let reply = self.call(Procedure::StorageVolLookupByName, args)?;
        Volume::decode(&mut Decoder::new(&reply))
    }

    /// `virStorageVolDelete`.
    ///
    /// # Errors
    /// The socket, or what the daemon says.
    pub fn delete_volume(&self, volume: &Volume) -> Result<()> {
        let mut args = Encoder::default();
        volume.encode(&mut args);
        args.u32(0);
        self.call(Procedure::StorageVolDelete, args).map(drop)
    }
}
