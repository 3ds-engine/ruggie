use mlua::UserData;
use ruggie_lib::audio::streamed_sound::StreamedSound;


pub struct LuaStreamedSound(pub StreamedSound);

impl UserData for LuaStreamedSound{

}