//! The request and caller a plugin sees, on the host with no imports.

use losos_plugin::{Caller, Form, Person, Principal, Request, Response};

fn request(query: &str, principal: Principal) -> Request {
    Request {
        method: "GET".to_string(),
        path: "/api/x/a%20b".to_string(),
        route: "/api/x/{id}".to_string(),
        params: vec![("id".to_string(), "a b".to_string())],
        query: query.to_string(),
        headers: vec![("content-type".to_string(), "text/plain".to_string())],
        body: br#"{"n": 1}"#.to_vec(),
        caller: Caller {
            principal,
            remote: "192.168.1.2".to_string(),
            section: "look".to_string(),
        },
    }
}

#[test]
fn decodes_form_escapes() {
    assert_eq!(Form::decode("a+b%2Fc"), "a b/c");
    assert_eq!(Form::decode("100%"), "100%");
    assert_eq!(Form::decode("%zz"), "%zz");
    assert_eq!(Form::decode("%C3%A9"), "é");
}

#[test]
fn a_request_reads_its_params_query_headers_and_body() {
    let r = request("q=a+b&q=c&x=%2F&flag", Principal::Spare);
    assert_eq!(r.param("id"), Some("a b"));
    assert_eq!(r.header("Content-Type"), Some("text/plain"));
    assert_eq!(r.query_param("q").as_deref(), Some("c"), "the last wins");
    assert_eq!(r.query_param("x").as_deref(), Some("/"));
    assert_eq!(r.query_param("flag").as_deref(), Some(""));
    assert_eq!(r.json_value()["n"], 1);
    assert_eq!(r.clone().into_wit().query, r.query);
}

#[test]
fn callers_are_named_and_ranked() {
    let person = |admin| {
        Principal::Person(Person {
            name: "ana".to_string(),
            display_name: "Ana".to_string(),
            groups: vec![],
            admin,
        })
    };
    let c = request("", person(false)).caller;
    assert_eq!(c.name(), "ana");
    assert!(!c.is_admin());
    assert!(c.person().is_some());
    assert!(request("", person(true)).caller.is_admin());
    assert!(request("", Principal::Spare).caller.is_admin());
    assert!(!request("", Principal::Edge).caller.is_admin());
    assert_eq!(request("", Principal::Anonymous).caller.name(), "anonymous");
}

#[test]
fn responses_carry_json() {
    let r = Response::error(404, "no such note");
    assert_eq!(r.status, 404);
    assert_eq!(
        r.headers,
        [("content-type".to_string(), "application/json".to_string())]
    );
    assert_eq!(r.json_value()["error"], "no such note");
    let b = Response::bytes(200, "Image/PNG", vec![1]).header("X-A", "b");
    assert_eq!(b.headers[1], ("x-a".to_string(), "b".to_string()));
}
