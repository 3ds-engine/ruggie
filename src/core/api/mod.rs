use mlua::{AnyUserData, Lua, UserData};

use crate::core::{SharedRuggieLib, api::{audio::AudioApi, input::{InputApi, button::LuaButton}, renderer::Renderer2DApi}};

pub mod color;
pub mod renderer;
pub mod input;
pub mod audio;
/// Implemented by every Lua API object. `api_register` sets global type like tables into the lua 
/// state once
pub trait LuaApi {
    fn api_register(lua: &Lua) -> mlua::Result<()>;
}

/// Entry point for everything Lua-related that exposes `RuggieLib`.
#[derive(Clone, UserData)]
pub struct Api {
    renderer: AnyUserData, // This is actually a Renderer2DApi
    input: AnyUserData,
    audio: AnyUserData
}

impl Api {
    /// # Errors
    /// Fails if any Lua API can't be registered.
    pub fn new(rl: SharedRuggieLib, lua: &Lua) -> mlua::Result<Self> {
        color::LuaColor::api_register(lua)?;
        LuaButton::api_register(lua)?;

        let renderer_api = Renderer2DApi::new(rl.clone());
        let renderer = lua.create_userdata(renderer_api)?;

        let input_api = InputApi::new(rl.clone());
        let input = lua.create_userdata(input_api)?;

        let audio_api = AudioApi::new(rl.clone());
        let audio = lua.create_userdata(audio_api)?;

        Ok(Self {
            renderer,
            input,
            audio
        })
    }

    pub const fn renderer_userdata(&self) -> &AnyUserData{
        &self.renderer
    }

    pub const fn input_userdata(&self) -> &AnyUserData{
        &self.input
    }

    pub const fn audio_userdata(&self) -> &AnyUserData{
        &self.audio
    }
}
