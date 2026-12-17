use super::*;

#[test]
fn preserves_explicit_headers() {
    let url = "https://example.com/object?X-Amz-Signature=test%2Bsignature";
    let clients = [
        Client::new(),
        Client::new_external(),
        #[cfg(feature = "test-util")]
        Client::new_for_test(),
        #[cfg(feature = "test-util")]
        Client::new_external_for_test(),
    ];
    for client in clients {
        let request = client
            .put(url)
            .header("x-amz-checksum-crc32c", "EjRWeA==")
            .header(AUTHORIZATION, "AWS4-HMAC-SHA256 test-signature")
            .build()
            .unwrap()
            .wrapped;
        assert_eq!(request.url().as_str(), url);
        assert_eq!(request.headers().len(), 2);
        assert_eq!(request.headers()["x-amz-checksum-crc32c"], "EjRWeA==");
        assert_eq!(
            request.headers()[AUTHORIZATION],
            "AWS4-HMAC-SHA256 test-signature"
        );
    }
}
