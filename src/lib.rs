use mod_api::{self, Hooks};

#[derive(Default)]
pub struct TristanLibMod;

#[mod_api::horizon_mod]
impl Hooks for TristanLibMod {}
