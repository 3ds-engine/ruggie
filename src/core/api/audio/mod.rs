use mlua::{UserData, UserDataRef};

use crate::core::{SharedRuggieLib, api::audio::sound::LuaSound};

pub mod sound;

/// Lua-api wrapper around the input functionality of `RuggieLib`.
#[derive(Clone, UserData)]
pub struct AudioApi {
    #[lua(skip)]
    rl: SharedRuggieLib,
}

impl AudioApi{
     #[must_use]
    pub fn new(rl: SharedRuggieLib) -> Self {
        Self { rl }
    }
}

#[mlua::userdata_impl]
impl AudioApi {
    #[lua(name = "load_sound", infallible)]
    pub fn load_sound(&self, path: &str) -> Option<LuaSound>{
        match self.rl.borrow_mut().load_sound(path){
            Ok(sound) => {
                Some(LuaSound(sound))
            },
            Err(e) =>{
                eprintln!("{e}");
                None
            }
        }
    }

    #[lua(name = "play_sound", infallible)]
    pub fn play_sound(&self, sound: UserDataRef<LuaSound>){
        self.rl.borrow_mut().play_sound(&sound.0);
    }
}