use mlua::UserData;
use ruggie_lib::input::accelerometer::AccelerometerInfo;

#[derive(Debug, Clone, Copy)]
pub struct LuaAccelerometerInfo(pub AccelerometerInfo);

impl UserData for LuaAccelerometerInfo{
    fn add_fields<F: mlua::prelude::LuaUserDataFields<Self>>(fields: &mut F) {
        // Getters
        fields.add_field_method_get("x", |_, this| Ok(this.0.x));
        fields.add_field_method_get("y", |_, this| Ok(this.0.y));
        fields.add_field_method_get("z", |_, this| Ok(this.0.z));
    }
}