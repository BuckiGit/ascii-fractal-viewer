#![allow(unused)]

use crate::{
    complex_numbers::ComplexNumber,
    screen::{
        MapFunction::{Boolean, CharSet},
        Screen,
        ScreenScale::{Absolute, Relative},
    },
};

pub mod functions {
    use super::*;
    const X_RANGE: (isize, isize) = (-1, 1);
    const Y_RANGE: (isize, isize) = (-1, 1);

    fn is_linear(x: f32, y: f32) -> bool {
        return x == y;
    }

    fn is_square(x: f32, y: f32) -> bool {
        return y - 0.05 < x * x && x * x < y + 0.1;
    }

    fn is_cubic(x: f32, y: f32) -> bool {
        return y - 0.05 < x * x * x && x * x * x < y + 0.1;
    }

    pub fn unit_linear() {
        let screen = Screen::new(
            X_RANGE,
            Y_RANGE,
            Boolean(|x, y| {
                return is_linear(x, y);
            }),
        );

        let (screen_width, screen_height) = screen.dimensions();
        screen.print(
            screen_width * 10,
            screen_height * 10,
            Absolute,
            Absolute,
            ' ',
            'L',
        );
    }

    pub fn unit_square() {
        let screen = Screen::new(
            X_RANGE,
            Y_RANGE,
            Boolean(|x, y| {
                return is_square(x, y);
            }),
        );

        let (screen_width, screen_height) = screen.dimensions();
        screen.print(
            screen_width * 10,
            screen_height * 10,
            Absolute,
            Absolute,
            ' ',
            'S',
        );
    }

    pub fn unit_cubic() {
        let screen = Screen::new(
            X_RANGE,
            Y_RANGE,
            Boolean(|x, y| {
                return is_cubic(x, y);
            }),
        );

        let (screen_width, screen_height) = screen.dimensions();
        screen.print(
            screen_width * 10,
            screen_height * 10,
            Absolute,
            Absolute,
            ' ',
            'C',
        );
    }

    pub fn unit_all() {
        let screen = Screen::new(
            X_RANGE,
            Y_RANGE,
            CharSet(|x, y| {
                return match (x, y) {
                    _ if is_linear(x, y) && is_square(x, y) && is_cubic(x, y) => '#',
                    _ if is_linear(x, y) && is_square(x, y)
                        || is_linear(x, y) && is_cubic(x, y)
                        || is_square(x, y) && is_cubic(x, y) =>
                    {
                        '§'
                    }
                    _ if is_cubic(x, y) => 'C',
                    _ if is_square(x, y) => 'S',
                    _ if is_linear(x, y) => 'L',
                    _ => ' ',
                };
            }),
        );

        let (screen_width, screen_height) = screen.dimensions();
        screen.print(
            screen_width * 10,
            screen_height * 10,
            Absolute,
            Absolute,
            ' ',
            ' ',
        );
    }
}

pub mod equations {
    use super::*;

    const X_RANGE: (isize, isize) = (-1, 1);
    const Y_RANGE: (isize, isize) = (-1, 1);
    const N: usize = 3;

    pub fn unit_circle_border() {
        let screen = Screen::new(
            X_RANGE,
            Y_RANGE,
            Boolean(|x, y| {
                return 0.9 < x * x + y * y && x * x + y * y <= 1.1;
            }),
        );
        let (screen_width, screen_height) = screen.dimensions();
        screen.print(
            // *5  /  *2 to achieve square ratio
            screen_width * 5 * N,
            screen_height * 2 * N,
            Absolute,
            Absolute,
            ' ',
            '#',
        );
    }

    pub fn unit_circle_filled() {
        let screen = Screen::new(
            X_RANGE,
            Y_RANGE,
            CharSet(|x, y| {
                return match (x, y) {
                    _ if x * x + y * y < 0.9 => '+',  // fill
                    _ if x * x + y * y <= 1.1 => '#', // border
                    _ => ' ',
                };
            }),
        );
        let (screen_width, screen_height) = screen.dimensions();
        screen.print(
            // *5  /  *2 to achieve square ratio
            screen_width * 5 * N,
            screen_height * 2 * N,
            Absolute,
            Absolute,
            ' ',
            ' ',
        );
    }
}

pub mod mandelbrot {
    use super::*;

    const X_RANGE: (isize, isize) = (-2, 1);
    const Y_RANGE: (isize, isize) = (-1, 1);
    const N: usize = 3;

    pub fn simple_mandelbrot() {
        let screen = Screen::new(
            X_RANGE,
            Y_RANGE,
            Boolean(|x: f32, y: f32| -> bool {
                let mut c = ComplexNumber::new(0.0, 0.0);

                // TODO: try increasing upper bound --> more detailed image
                for _ in 0..5 {
                    c = c.sqr();
                    c = c.add(ComplexNumber::new(x, y));
                }
                return c.mag() < 2.0;
            }),
        );

        let (w, h) = screen.dimensions();
        screen.print(w * 2 * N, h * N, Absolute, Absolute, ' ', '*');
    }

    pub fn advanced_mandelbrot() {
        let screen = Screen::new(
            (-2, 1),
            (-1, 1),
            CharSet(|x, y| {
                let mut c = ComplexNumber::new(0.0, 0.0);
                let mut points = Vec::new();
                let mut orbit = Vec::new();
                let chars = [' ', '#', '+', '*', '.', ' '];

                for _ in 0..25 {
                    c = c.sqr();
                    c = c.add(ComplexNumber::new(x, y));

                    points.push((c.get_a().round(), c.get_bi().round()));
                }

                for point in &points {
                    if !orbit.contains(&point) {
                        orbit.push(point);
                    }
                }

                return match chars.get(orbit.len().min(chars.len() - 1)) {
                    Some(c) => *c,
                    None => unreachable!(),
                };
            }),
        );

        let (w, h) = screen.dimensions();
        screen.print(w * 2 * N, h * N, Absolute, Absolute, ' ', ' ');
    }
}

pub mod julia {
    use super::*;

    const X_RANGE: (isize, isize) = (-1, 1);
    const Y_RANGE: (isize, isize) = (-1, 1);
    const N: usize = 25;

    pub fn simple_julia() {
        let screen = Screen::new(
            X_RANGE,
            Y_RANGE,
            Boolean(|x: f32, y: f32| -> bool {
                let mut c = ComplexNumber::new(x as f32, y as f32);

                // TODO: try increasing upper bound --> more detailed image
                for _ in 0..5 {
                    c = c.sqr();

                    // TODO: try using different complex numbers --> different sets
                    c = c.add(ComplexNumber::new(0.39, 0.4));
                }
                return 0.4 < c.mag() && c.mag() < 2.0;
            }),
        );

        let (w, h) = screen.dimensions();
        screen.print(w * 2 * N, h * N, Absolute, Absolute, ' ', '*');
    }

    pub fn advanced_julia() {
        let screen = Screen::new(
            (-2, 2),
            (-1, 1),
            CharSet(|x, y| {
                let mut c = ComplexNumber::new(x, y);
                let mut points = Vec::new();
                let mut orbit = Vec::new();
                let chars = [' ', '#', '+', '*', '.', ' '];

                for _ in 0..25 {
                    c = c.sqr();

                    // TODO: try using different complex numbers --> different sets
                    c = c.add(ComplexNumber::new(-0.8, 0.0));

                    points.push((c.get_a().round(), c.get_bi().round()));
                }

                for point in &points {
                    if !orbit.contains(&point) {
                        orbit.push(point);
                    }
                }

                return match chars.get(orbit.len().min(chars.len() - 1)) {
                    Some(c) => *c,
                    None => unreachable!(),
                };
            }),
        );

        let (w, h) = screen.dimensions();
        screen.print(w * 2 * N, h * N, Absolute, Absolute, ' ', ' ');
    }
}
