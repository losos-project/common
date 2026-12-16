//! The host side of `wit/`, generated.

wasmtime::component::bindgen!({
    world: "plugin",
    path: "wit",
    imports: { default: trappable },
    with: {
        "losos:plugin/http.body": crate::imports::BodyStream,
        "losos:plugin/lock.guard": crate::imports::LockGuard,
    },
});
