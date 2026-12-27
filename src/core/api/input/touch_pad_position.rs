use mlua::{UserData, UserDataFields};

#[derive(Debug, Clone, Copy)]
pub struct LuaTouchPadPosition {
    pub x: u16,
    pub y: u16,
}

impl UserData for LuaTouchPadPosition {
    fn add_fields<F: UserDataFields<Self>>(fields: &mut F) {
        fields.add_field_method_get("x", |_, this| Ok(this.x));
        fields.add_field_method_get("y", |_, this| Ok(this.y));
    }
}