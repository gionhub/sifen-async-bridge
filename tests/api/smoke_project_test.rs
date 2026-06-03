#[test]
fn project_name_is_sifen_async_bridge() {
    assert_eq!(env!("CARGO_PKG_NAME"), "sifen-async-bridge");
}
