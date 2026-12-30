local FG_COLOR = Color.PINK
local BG_COLOR = Color.GRAY
local OUTLINE_COLOR = Color.BLACK

local A
local B
local X
local Y
local R
local L
local ZR
local ZL
local Start
local Select
local Up
local Down
local Left
local Right
local TouchPosition

local sound

local SCENE = {
	render = function(render)
		render:draw_top()
		render:clear(BG_COLOR)

		local screen_width, screen_height = render:screen_dimensions()

		--DPAD
		render:line(0, screen_height/2, 20, screen_height/2, 5, Left and Color.GREEN or Color.RED)
		render:line(20, screen_height/2, 40, screen_height/2, 5, Right and Color.GREEN or Color.RED)
		render:line(20, screen_height/2 - 20, 20, screen_height/2, 5, Up and Color.GREEN or Color.RED)
		render:line(20, screen_height/2, 20, screen_height/2 + 20, 5, Down and Color.GREEN or Color.RED)

		--Buttons
		render:rectangle(screen_width - 20, screen_height/2 -5, 10, 10, A and Color.GREEN or Color.RED)
		render:rectangle(screen_width - 30, screen_height/2 + 20, 10, 10, B and Color.GREEN or Color.RED)
		render:rectangle(screen_width - 30, screen_height/2 - 20, 10, 10, X and Color.GREEN or Color.RED)
		render:rectangle(screen_width - 40, screen_height/2 - 5, 10, 10, Y and Color.GREEN or Color.RED)

		render:draw_bottom()
		render:clear(TouchPosition == nil and Color.RED or BG_COLOR)

		if TouchPosition ~= nil then
			local x = TouchPosition.x
			local y = TouchPosition.y

			render:rectangle(x - 10, y - 10, 20, 20, Color.GREEN)
		end

	end,

	update = function(xd)

        local input = api.input

		A = input:button_held(Button.A)
		B = input:button_held(Button.B)
		X = input:button_held(Button.X)
		Y = input:button_held(Button.Y)
		R = input:button_held(Button.R)
		L = input:button_held(Button.L)
		ZR = input:button_held(Button.ZR)
		ZL = input:button_held(Button.ZL)
		Start = input:button_held(Button.Start)
		Select = input:button_held(Button.Select)
		Up = input:button_held(Button.DPadUp)
		Down = input:button_held(Button.DPadDown)
		Left = input:button_held(Button.DPadLeft)
		Right = input:button_held(Button.DPadRight)

		TouchPosition = input:touch_pad_position()

        if input:button_pressed(Button.A) then
            api.audio:play_sound(sound)
        end

		print(tostring(A))
	end,

	init = function(world)
        sound = api.audio:load_sound("romfs:/audio/gunshot.mp3")
	end,
}

return SCENE
