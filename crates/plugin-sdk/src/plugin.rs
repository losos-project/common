//! What a plugin implements, and the macro that exports it.

use crate::{Log, Request, Response};

/// What a plugin does. Only [`Plugin::handle`] is required.
pub trait Plugin {
    /// One request to a route the manifest lists.
    fn handle(req: Request) -> Response;

    /// A manifest timer fired, or `start` once when the host starts.
    fn tick(_timer: &str) {}

    /// A job this plugin spawned with [`crate::Jobs::spawn`].
    fn run(_kind: &str, _input: &[u8]) {}
}

/// Panics go to the journal before the instance traps: wasm32 has no
/// stderr, and a silent 500 is the worst kind.
pub struct Panics;

impl Panics {
    /// Every export calls this first. Each call is a fresh instance, so
    /// the hook is set once per instance.
    pub fn install() {
        std::panic::set_hook(Box::new(|info| {
            Log::error(&format!("panic: {info}"));
        }));
    }
}

/// Export a type that implements [`Plugin`] as this component's plugin.
#[macro_export]
macro_rules! export {
    ($plugin:ty) => {
        #[doc(hidden)]
        struct __LososExport;

        impl $crate::bindings::exports::losos::plugin::handler::Guest for __LososExport {
            fn handle(
                request: $crate::bindings::losos::plugin::types::Request,
            ) -> $crate::bindings::losos::plugin::types::Response {
                $crate::Panics::install();
                <$plugin as $crate::Plugin>::handle($crate::Request::from_wit(request)).into_wit()
            }
        }

        impl $crate::bindings::exports::losos::plugin::background::Guest for __LososExport {
            fn tick(timer: String) {
                $crate::Panics::install();
                <$plugin as $crate::Plugin>::tick(&timer)
            }

            fn run(kind: String, input: Vec<u8>) {
                $crate::Panics::install();
                <$plugin as $crate::Plugin>::run(&kind, &input)
            }
        }

        // Only a wasm32 build exports anything: the export names hold `:`,
        // which a host linker refuses, and a host build of a plugin exists
        // only to run its unit tests.
        #[cfg(target_arch = "wasm32")]
        $crate::bindings::export_bindings!(__LososExport);
        #[cfg(not(target_arch = "wasm32"))]
        const _: fn($crate::Request) -> $crate::Response = <$plugin as $crate::Plugin>::handle;
    };
}
