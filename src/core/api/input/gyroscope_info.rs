use mlua::UserData;
use ruggie_lib::input::gyroscope::GyroscopeInfo;

#[derive(Debug, Clone, Copy)]
pub struct LuaGyroscopeInfo(pub GyroscopeInfo);

impl UserData for LuaGyroscopeInfo{
    fn add_fields<F: mlua::prelude::LuaUserDataFields<Self>>(fields: &mut F) {
        // Getters
        fields.add_field_method_get("roll", |_, this| Ok(this.0.roll));
        fields.add_field_method_get("pitch", |_, this| Ok(this.0.pitch));
        fields.add_field_method_get("yaw", |_, this| Ok(this.0.yaw));
    }
}