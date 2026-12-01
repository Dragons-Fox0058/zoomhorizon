use mod_api::{
    self, ClientHost, Hooks, KeyConflictContext, KeyRegistration, Registrar,
    RegistrationContext, Zoom, ZoomEvent,
};

#[derive(Default)]
struct ZoomHorizon;

#[mod_api::horizon_mod]
impl Hooks for ZoomHorizon {
    fn register(&self, registrar: &mut dyn Registrar, _context: &RegistrationContext) {
        registrar.register_key_mapping(
            KeyRegistration::new("zoom", "key.keyboard.c")
                .label("key.zoomhorizon.zoom")
                .context(KeyConflictContext::InGame),
        );
    }

    fn zoom(&self, host: &dyn ClientHost, _event: &mut ZoomEvent) -> Option<Zoom> {
        if !host.is_down("zoomhorizon", "zoom") {
            return None;
        }

        Some(Zoom {
            factor: 20.0,
            smooth: true,
            turn: 0.05,
        })
    }
}
