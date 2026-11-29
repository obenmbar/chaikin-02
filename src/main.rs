mod chaikin;
mod input;

use macroquad::prelude::*;
use chaikin::{chaikin_steps, Point};
use input::{handle_input_and_timer, AppState};

#[macroquad::main("Chaikin's Algorithm")]
async fn main() {
    let mut state = AppState::new();

    loop {
        if !handle_input_and_timer(&mut state) {
            break;
        }

        clear_background(BLACK);

        for pt in &state.points {
            draw_circle_lines(pt.x, pt.y, 2.5, 1.0, WHITE);
        }

        if state.animating && state.points.len() >= 2 {
            let curve_points: Vec<Point> = if state.points.len() == 2 || state.step == 0 {
                state.points.clone()
            } else {
                let mut pts = Vec::new();
                pts.push(state.points[0]);
                pts.extend(chaikin_steps(&state.points, state.step));
                pts.push(*state.points.last().unwrap());
                pts
            };

            for pair in curve_points.windows(2) {
                draw_line(pair[0].x, pair[0].y, pair[1].x, pair[1].y, 1.5,  Color::from_rgba(70, 130, 180, 255));
            }
        }

        if state.show_empty_msg {
            draw_text("Please place at least 1 point first!", 20.0, 30.0, 22.0, RED);
        } else if state.animating && state.points.len() >= 3 {
            draw_text(&format!("Step: {} / 7", state.step), 20.0, 30.0, 22.0, GREEN);
        } else {
            draw_text("Left Click: Add point | Enter: Animate | C: Clear | Esc: Quit", 20.0, 30.0, 20.0, GRAY);
        }

        next_frame().await;
    }
}