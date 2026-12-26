use mlua::{UserData, UserDataRef};

use crate::core::{SharedRuggieLib, api::button::LuaButton};

/// Lua-api wrapper around the input functionality of `RuggieLib`.
#[derive(Clone, UserData)]
pub struct InputApi {
    #[lua(skip)]
    rl: SharedRuggieLib,
}

impl InputApi {
    #[must_use]
    pub const fn new(rl: SharedRuggieLib) -> Self {
        Self { rl }
    }
}

#[mlua::userdata_impl]
impl InputApi {
    #[lua(name = "button_held", infallible)]
    pub fn button_held(&self, button : UserDataRef<LuaButton>) -> bool{
        self.rl.borrow().button_held(button.0)
    }

    #[lua(name = "button_pressed", infallible)]
    pub fn button_pressed(&self, button : UserDataRef<LuaButton>) -> bool{
        self.rl.borrow().button_pressed(button.0)
    }

    #[lua(name = "button_released", infallible)]
    pub fn button_released(&self, button : UserDataRef<LuaButton>) -> bool{
        self.rl.borrow().button_released(button.0)
    }
}