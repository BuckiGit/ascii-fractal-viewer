#[allow(unused_imports)]
use crate::{
    complex_numbers::ComplexNumber,
    screen::{
        MapFunction::{Boolean, CharSet},
        Screen,
        ScreenScale::{Absolute, Relative},
    },
};

mod complex_numbers;
mod examples;
mod screen;

/*******************************************|
| TODOS:                                    |
|   - Check examples for "TODO:"s           |
|   - Adjust intervalls (x_range, y_range)  |
|*******************************************/

fn main() {
    examples::mandelbrot::simple_mandelbrot();
    // examples::julia::simple_julia();
}
