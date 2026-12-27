pub mod button;
pub mod touch_pad_position;
pub mod gyroscope_info;
pub mod accelerometer_info;


use mlua::{UserData, UserDataRef};

use crate::core::{SharedRuggieLib, api::input::{accelerometer_info::LuaAccelerometerInfo, button::LuaButton, gyroscope_info::LuaGyroscopeInfo, touch_pad_position::LuaTouchPadPosition}};

/// Lua-api wrapper around the input functionality of `RuggieLib`.
#[derive(Clone, UserData)]
pub struct InputApi {
    #[lua(skip)]
    rl: SharedRuggieLib,
}

impl InputApi {
    #[must_use]
    pub fn new(rl: SharedRuggieLib) -> Self {

        //Gyroscope and Accelerometer are set to true by default
        if let Err(err) = rl.borrow_mut().set_accelerometer(true){
            eprintln!("{err}");
        }

        if let Err(err) = rl.borrow_mut().set_gyroscope(true){
            eprintln!("{err}");
        }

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

    #[lua(name = "slider_3d_state", infallible)]
    pub fn slider_3d_state(&self) -> f32{
        self.rl.borrow().get_3d_slider_state()
    }

    #[lua(name = "slider_volume_state", infallible)]
    pub fn slider_volume_state(&self) -> f32{
        self.rl.borrow().get_volume_slider_state()
    }

    #[lua(name = "circle_pad_state", infallible)]
    pub fn circle_pad(&self) -> (f32, f32){
        self.rl.borrow().circlepad_direction()
    }

    #[lua(name = "c_stick_state", infallible)]
    pub fn c_stick_state(&self) -> (f32, f32){
        self.rl.borrow().c_stick_direction()
    }

    #[lua(name = "touch_pad_position", infallible)]
    pub fn touch_pad_position(&self) -> Option<LuaTouchPadPosition>{
        self.rl.borrow().touch_pad_position().map(|tuple| LuaTouchPadPosition { 
            x: tuple.0, 
            y: tuple.1 
        })
    }

    #[lua(name = "gyroscope_info", infallible)]
    pub fn gyroscope_info(&self) -> Option<LuaGyroscopeInfo>{
        match self.rl.borrow().get_gyroscope_info(){
            Ok(info) => Some(LuaGyroscopeInfo(info)),
            Err(e) => {
                println!("{e}");
                None
            }
        }
    }

    #[lua(name = "accelerometer_info", infallible)]
    pub fn accelerometer_info(&self) -> Option<LuaAccelerometerInfo>{
        match self.rl.borrow().get_accelerometer_vector(){
            Ok(info) => Some(LuaAccelerometerInfo(info)),
            Err(e) => {
                println!("{e}");
                None
            }
        }
    }
}