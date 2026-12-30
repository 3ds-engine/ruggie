use mlua::{UserData, UserDataRef};

use crate::core::{SharedRuggieLib, api::audio::{sound::LuaSound, streamed_sound::LuaStreamedSound}};

pub mod sound;
pub mod streamed_sound;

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

    #[lua(name = "load_stream", infallible)]
    pub fn load_stream(&self, path: &str) -> Option<LuaStreamedSound>{
        match self.rl.borrow_mut().load_streamed_sound(path){
            Ok(sound) => {
                Some(LuaStreamedSound(sound))
            },
            Err(e) =>{
                eprintln!("{e}");
                None
            }
        }
    }

    #[lua(name = "play_stream", infallible)]
    pub fn play_stream(&self, sound: UserDataRef<LuaStreamedSound>, looping: bool){
        match self.rl.borrow_mut().play_streamed_sound(&sound.0, looping){
            Ok(()) =>{},
            Err(e) =>{
                eprintln!("{e}");
            }
        }
    }

    #[lua(name = "pause_stream", infallible)]
    pub fn pause_stream(&self, sound: UserDataRef<LuaStreamedSound>){
        match self.rl.borrow_mut().pause_streamed_sound(&sound.0){
            Ok(()) =>{},
            Err(e) =>{
                eprintln!("{e}");
            }
        }
    }

    #[lua(name = "stream_paused", infallible)]
    pub fn stream_paused(&self, sound: UserDataRef<LuaStreamedSound>) -> bool{
        self.rl.borrow_mut().is_sound_paused(&sound.0)
    }
}