use ghcr_cache_core::{BucketAddress, BucketRequest, Listing};

fn address() -> BucketAddress {
    BucketAddress::parse("https://key:s3cret@storage.example/nars?region=eu-central-1")
        .expect("an address")
}

#[test]
fn an_address_keeps_its_secret() {
    let address = address();
    assert_eq!(address.secret(), "s3cret");
    assert_eq!(
        format!("{address:?}"),
        "BucketAddress(storage.example/nars)"
    );
    for other in [
        "",
        "https://storage.example/nars",
        "https://key:s3cret@storage.example/",
        "https://key@storage.example/nars",
    ] {
        assert_eq!(BucketAddress::parse(other), None, "{other}");
    }
}

#[test]
fn a_request_is_written_as_the_bucket_does() {
    let address = address();
    let object = BucketRequest::nar("sha256:abc");
    let request = BucketRequest::on(&address, "PUT", &object, 1_798_668_300);
    let query = "X-Amz-Algorithm=AWS4-HMAC-SHA256\
        &X-Amz-Credential=key%2F20261230%2Feu-central-1%2Fs3%2Faws4_request\
        &X-Amz-Date=20261230T220500Z&X-Amz-Expires=600&X-Amz-SignedHeaders=host";
    assert_eq!(
        request.canonical(),
        format!("PUT\n/nars/nar/abc\n{query}\nhost:storage.example\n\nhost\nUNSIGNED-PAYLOAD")
    );
    assert_eq!(
        request.to_sign("ff"),
        "AWS4-HMAC-SHA256\n20261230T220500Z\n20261230/eu-central-1/s3/aws4_request\nff"
    );
    assert_eq!(
        request.link("77"),
        format!("https://storage.example/nars/nar/abc?{query}&X-Amz-Signature=77")
    );
}

#[test]
fn a_list_names_objects_and_goes_on_after_the_last() {
    let address = address();
    let link = BucketRequest::list(&address, "nar/abc", 2, 0).link("");
    assert!(
        link.contains("&list-type=2&max-keys=2&start-after=nar%2Fabc&"),
        "{link}"
    );
    let xml = "<R><Contents><Key>nar/a</Key><Size>5</Size></Contents>\
        <Contents><Size>7</Size><Key>nar/b</Key></Contents></R>";
    let objects = [("nar/a".to_string(), 5), ("nar/b".to_string(), 7)];
    assert_eq!(Listing::read(xml), objects);
    assert!(Listing::read("<R></R>").is_empty());
}
