//! A bucket that takes signed links and can be made to refuse everything.

use std::{
    collections::BTreeMap,
    net::TcpListener,
    sync::{Mutex, PoisonError},
    thread,
};

use actix_web::{
    App, HttpRequest, HttpResponse, HttpServer,
    http::Method,
    rt,
    web::{self, Bytes, Data},
};

#[derive(Default)]
struct Objects {
    all: Mutex<BTreeMap<String, Bytes>>,
}

pub(crate) struct StubBucket;

impl StubBucket {
    /// Its address, for the proxy's settings.
    pub(crate) fn start() -> String {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind the bucket");
        let address = listener.local_addr().expect("the bucket's address");
        let objects = Data::new(Objects::default());
        thread::spawn(move || {
            rt::System::new().block_on(async {
                HttpServer::new(move || {
                    let app = App::new().app_data(objects.clone());
                    app.default_service(web::to(StubBucket::answer))
                })
                .workers(1)
                .listen(listener)
                .expect("listen as the bucket")
                .run()
                .await
            })
        });
        format!("http://key:s3cret@{address}/nars?region=eu-central-1")
    }

    /// `/closed` stops it as a used up plan would.
    async fn answer(request: HttpRequest, body: Bytes, objects: Data<Objects>) -> HttpResponse {
        std::future::ready(()).await;
        let mut all = objects.all.lock().unwrap_or_else(PoisonError::into_inner);
        if request.path() == "/closed" {
            all.insert("closed".to_string(), Bytes::new());
            return HttpResponse::Ok().finish();
        }
        if all.contains_key("closed") {
            return HttpResponse::PaymentRequired().finish();
        }
        if !request.query_string().contains("&X-Amz-Signature=") {
            return HttpResponse::Forbidden().finish();
        }
        let object = request
            .path()
            .trim_start_matches("/nars")
            .trim_start_matches('/');
        if request.method() == Method::PUT {
            all.insert(object.to_string(), body);
            return HttpResponse::Ok().finish();
        }
        if !object.is_empty() {
            return all.get(object).map_or_else(
                || HttpResponse::NotFound().finish(),
                |held| HttpResponse::Ok().body(held.clone()),
            );
        }
        let list: Vec<String> = all
            .iter()
            .map(|(key, held)| (key, held.len()))
            .map(|(key, size)| format!("<Contents><Key>{key}</Key><Size>{size}</Size></Contents>"))
            .collect();
        HttpResponse::Ok().body(list.concat())
    }
}
