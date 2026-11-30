use crate::screen::MapFunction;
#[allow(unused_imports)]
use crate::{
    complex_numbers::ComplexNumber,
    iteration_screen::IterationScreen,
    screen::{
        MapFunction::{Boolean, CharSet},
        Screen,
        ScreenScale::{Absolute, Relative},
    },
    shared_type::{Shared, shared_from},
};

#[macro_use]
mod complex_numbers;
mod examples;
mod iteration_screen;
mod screen;
#[macro_use]
mod shared_type;

/*******************************************|
| TODOS:                                    |
|   - Check examples for "TODO:"s           |
|   - Adjust intervalls (x_range, y_range)  |
|*******************************************/

fn main() {
    /* Iteration Screen Macro
    iteration_screen_with!(
        vars: [
            _a: u8 = 7,
            _b: bool = false,
            _c: char = 'c',
        ],
        rules: (_i) {},
        screen: _screen {
            x: (0, 0),
            y: (0, 0),
            |_, _, _| { false },
        }
    );
    //~~~*/
    /* Iteration Screen - Mandelbrot
    let iterations = shared_from(1 as usize);

    let mut screen = iteration_screen::IterationScreen::new(
        (-2, 1),
        (-1, 1),
        |x: f32, y: f32, _| -> bool {
            let mut c = ComplexNumber::new(0.0, 0.0);

            for _ in 0..*to_mutex_guard!(iterations.clone()) {
                c = c.sqr();
                c = c.add(ComplexNumber::new(x, y));
            }
            return c.mag() < 2.0;
        },
        |i| {
            *to_mutex_guard!(iterations.clone()) = i;
        },
    );

    for step in 0..24 {
        if step % 3 == 0 {
            screen.print_screen(120, 60, Absolute, Absolute, ' ', '#', false);
            std::thread::sleep(std::time::Duration::from_secs_f32(2.5));
        } else {
            screen.iterate();
        }
    }
    //~~~*/

    /* Iteration Screen - Bifurcation
    fn calculate_population(x: f32, mut s: f32, r: f32, i: usize) -> Vec<(f32, f32)> {
        // [calculation] speed through
        for _ in 0..(i + (i % 2)) / 2 {
            s = s * r * (1.0 - s);
        }

        // alternating point calculation
        let mut pts: Vec<(f32, f32)> = Vec::new();
        for _ in 0..i {
            s = s * r * (1.0 - s);
            if !pts.contains(&(x, s)) {
                pts.push((x, s))
            }
        }

        return pts;
    }

    let start_population: f32 = 0.66;
    let points: Shared<Vec<Vec<(f32, f32)>>> = shared_from(vec![vec![(0.0, 0.0)]]);

    let mut screen = iteration_screen::IterationScreen::new(
        (0, 5),
        (-5, 5),
        |x, y, _| {
            let tolerance = 0.1;

            for y_line in to_mutex_guard!(points).iter_mut() {
                for point in y_line {
                    if point.0 > x {
                        return false;
                    }

                    if (x - tolerance < point.0 && point.0 < x + tolerance)
                        && (y - tolerance < point.1 && point.1 < y + tolerance)
                    {
                        return true;
                    }
                }
            }

            return false;
        },
        |i| {
            // calculate repeating points
            let local_points = calculate_population(
                (i as f32) / 10.0,
                start_population.clone(),
                i as f32,
                i * 10,
            );

            // assign repeating points to set
            to_mutex_guard!(points).push(local_points);
        },
    );

    let (sx, _) = screen.dimensions();

    for _ in 0..sx
    /* * 10*/
    {
        screen.iterate();
    }

    let (sw, sh) = (50, 15);

    screen.print_screen(sw, sh, Absolute, Absolute, ' ', '.', true);

    for _ in 0..sw {
        print!("*");
    }

    println!();

    println!("{:?}", to_mutex_guard!(points));

    //~~~*/

    // examples::mandelbrot::simple_mandelbrot();
    // examples::julia::simple_julia();
}
