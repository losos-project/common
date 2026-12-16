//! `http`, through curl.

use super::{BodyStream, HostState};
use crate::bound::Bound;
use crate::net::Endpoints;
use crate::wit::Error;
use crate::wit::http::{Host, HostBody, Incoming, Outgoing, Streamed};
use wasmtime::component::Resource;

impl HostBody for HostState {
    fn read(
        &mut self,
        body: Resource<BodyStream>,
        max: u32,
    ) -> wasmtime::Result<Result<Option<Vec<u8>>, Error>> {
        let stream = self.table.get_mut(&body)?;
        Ok(stream.0.read(usize::try_from(max).unwrap_or(usize::MAX)))
    }

    fn drop(&mut self, body: Resource<BodyStream>) -> wasmtime::Result<()> {
        self.table.delete(body)?;
        Ok(())
    }
}

impl Host for HostState {
    fn fetch(
        &mut self,
        request: Outgoing,
        max_body: u64,
    ) -> wasmtime::Result<Result<Incoming, Error>> {
        let endpoints = Endpoints(&self.plugin.manifest.http);
        let r = endpoints.send(&request, self.deadline).and_then(|mut ex| {
            let body = ex.read_all(max_body.min(Bound::MaxRead.bytes_u64()))?;
            Ok(Incoming {
                status: ex.status,
                headers: std::mem::take(&mut ex.headers),
                body,
            })
        });
        Ok(self.noted("http.fetch", r))
    }

    fn send(&mut self, request: Outgoing) -> wasmtime::Result<Result<Streamed, Error>> {
        let endpoints = Endpoints(&self.plugin.manifest.http);
        let r = endpoints.send(&request, self.deadline);
        match self.noted("http.send", r) {
            Ok(mut ex) => {
                let status = ex.status;
                let headers = std::mem::take(&mut ex.headers);
                let body = self.table.push(BodyStream(ex))?;
                Ok(Ok(Streamed {
                    status,
                    headers,
                    body,
                }))
            }
            Err(e) => Ok(Err(e)),
        }
    }
}
