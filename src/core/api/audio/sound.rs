use mlua::UserData;
use ruggie_lib::audio::sound::Sound;


pub struct LuaSound(pub Sound);

impl UserData for LuaSound{

}