use mlua::{UserData, UserDataRef};

use crate::core::{SharedRuggieLib, api::color::LuaColor};

/// Lua-api wrapper around the 2D rendering functionality of `RuggieLib`.
#[derive(Clone, UserData)]
pub struct Renderer2DApi {
    #[lua(skip)]
    rl: SharedRuggieLib,
}

impl Renderer2DApi {
    #[must_use]
    pub const fn new(rl: SharedRuggieLib) -> Self {
        Self { rl }
    }
}

#[mlua::userdata_impl]
impl Renderer2DApi {
    // Screen handling

    #[lua(name = "draw_top", infallible)]
    pub fn draw_top(&mut self) {
        self.rl.borrow_mut().draw_top_left();
    }

    #[lua(name = "draw_bottom", infallible)]
    pub fn draw_bottom(&mut self) {
        self.rl.borrow_mut().draw_bottom();
    }

    #[lua(name = "screen_width", infallible)]
    pub fn screen_width(&self) -> u32 {
        self.rl.borrow().screen_witdh()
    }

    #[lua(name = "screen_height", infallible)]
    pub fn screen_height(&self) -> u32 {
        self.rl.borrow().screen_height()
    }

    #[lua(name = "screen_dimensions", infallible)]
    pub fn screen_dimensions(&self) -> (u32, u32) {
        self.rl.borrow().screen_dimensions()
    }

    #[lua(name = "clear", infallible)]
    pub fn clear(&self, color: UserDataRef<LuaColor>) {
        self.rl.borrow_mut().clear_screen(color.0);
    }

    // Primitives

    #[lua(name = "line", infallible)]
    pub fn draw_line(
        &self,
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        thickness: u16,
        color: UserDataRef<LuaColor>,
    ) {
        self.rl
            .borrow()
            .draw_line(x0, y0, x1, y1, thickness, color.0);
    }

    // Shapes

    #[lua(name = "rectangle", infallible)]
    pub fn draw_rectangle(&self, x: f32, y: f32, w: f32, h: f32, color: UserDataRef<LuaColor>) {
        self.rl.borrow().draw_rectangle(x, y, w, h, color.0);
    }

    #[lua(name = "triangle", infallible)]
    pub fn draw_triangle(
        &self,
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        color: UserDataRef<LuaColor>,
    ) {
        self.rl
            .borrow()
            .draw_triangle(x0, y0, x1, y1, x2, y2, color.0);
    }

    #[lua(name = "circle", infallible)]
    pub fn draw_circle(&self, x: f32, y: f32, r: f32, color: UserDataRef<LuaColor>) {
        self.rl.borrow().draw_circle(x, y, r, color.0);
    }

    #[lua(name = "ellipse", infallible)]
    pub fn draw_ellipse(&self, x: f32, y: f32, rx: f32, ry: f32, color: UserDataRef<LuaColor>) {
        self.rl.borrow().draw_ellipse(x, y, rx, ry, color.0);
    }

    // Outlines

    #[lua(name = "rectangle_outline", infallible)]
    pub fn draw_rectangle_outline(
        &self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        thickness: u16,
        color: UserDataRef<LuaColor>,
    ) {
        self.rl
            .borrow()
            .draw_rectangle_outline(x, y, w, h, thickness, color.0);
    }

    #[lua(name = "triangle_outline", infallible)]
    pub fn draw_triangle_outline(
        &self,
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        thickness: u16,
        color: UserDataRef<LuaColor>,
    ) {
        self.rl
            .borrow()
            .draw_triangle_outline(x0, y0, x1, y1, x2, y2, thickness, color.0);
    }

    #[lua(name = "circle_outline", infallible)]
    pub fn draw_circle_outline(
        &self,
        x: f32,
        y: f32,
        r: f32,
        sides: u16,
        thickness: u16,
        color: UserDataRef<LuaColor>,
    ) {
        self.rl
            .borrow()
            .draw_circle_outline(x, y, r, sides, thickness, color.0);
    }

    #[lua(name = "ellipse_outline", infallible)]
    pub fn draw_ellipse_outline(
        &self,
        x: f32,
        y: f32,
        rx: f32,
        ry: f32,
        sides: u16,
        thickness: u16,
        color: UserDataRef<LuaColor>,
    ) {
        self.rl
            .borrow()
            .draw_ellipse_outline(x, y, rx, ry, sides, thickness, color.0);
    }
}
