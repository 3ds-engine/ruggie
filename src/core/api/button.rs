use mlua::{Lua, UserData};
use ruggie_lib::input::buttons::Button;

use crate::core::api::LuaApi;
#[derive(Debug, Clone, Copy)]
pub struct LuaButton(pub Button);

impl LuaApi for LuaButton{
    fn api_register(lua: &Lua) -> mlua::Result<()>{
        let button = lua.create_table()?;

        //Constants
        button.set("A", LuaButton(Button::A))?;
        button.set("B", LuaButton(Button::B))?;
        button.set("X", LuaButton(Button::X))?;
        button.set("Y", LuaButton(Button::Y))?;
        button.set("R", LuaButton(Button::R))?;
        button.set("L", LuaButton(Button::L))?;
        button.set("ZR", LuaButton(Button::ZR))?;
        button.set("ZL", LuaButton(Button::ZL))?;
        button.set("Start", LuaButton(Button::Start))?;
        button.set("Select", LuaButton(Button::Select))?;
        button.set("DPadDown", LuaButton(Button::DPadDown))?;
        button.set("DPadLeft", LuaButton(Button::DPadLeft))?;
        button.set("DPadRight", LuaButton(Button::DPadRight))?;
        button.set("DPadUp", LuaButton(Button::DPadUp))?;

        lua.globals().set("Button", button)?;

        Ok(())
    }
}

impl UserData for LuaButton{
    //No functions needed
}