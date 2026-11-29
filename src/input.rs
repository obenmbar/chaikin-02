use macroquad::prelude::*;
use crate::chaikin::Point;

pub struct AppState {
    pub points: Vec<Point>,
    pub animating: bool,
    pub step: usize,
    pub timer: f32,
    pub show_empty_msg: bool,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            points: Vec::new(),
            animating: false,
            step: 0,
            timer: 0.0,
            show_empty_msg: false,
        }
    }
}


pub fn handle_input_and_timer(state: &mut AppState) -> bool {
    
    if is_key_pressed(KeyCode::Escape) {
        return false;
    }

    if is_key_pressed(KeyCode::C) {
        state.points.clear();
        state.animating = false;
        state.step = 0;
        state.timer = 0.0;
        state.show_empty_msg = false;
    }

    if is_mouse_button_pressed(MouseButton::Left) {
        let (mx, my) = mouse_position();
        let exist = state.points.iter().any(|point| point.x == mx&& point.y == my);
        let margin = 1.0;
        let youcan = mx > margin && mx < screen_width() - margin && my > margin && my < screen_height() - margin; 

        if !exist  && youcan{
            state.points.push(Point::new(mx, my));
        }
        
        state.show_empty_msg = false;
        state.animating = false;
        state.step = 0;
        state.timer = 0.0;
    }

    if is_key_pressed(KeyCode::Enter) {
        if state.points.is_empty() {
            state.show_empty_msg = true;
        } else {
            state.show_empty_msg = false;
            state.animating = true;
            state.step = 0;
            state.timer = 0.0;
        }
    }


    if state.animating && state.points.len() >= 3 {
        state.timer += get_frame_time();
        if state.timer >= 0.5 {
            state.timer = 0.0;
            state.step = (state.step + 1) % 8; 
        }
    }

    true
}