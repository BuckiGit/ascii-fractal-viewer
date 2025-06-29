#[allow(dead_code)]
pub enum MapFunction {
    Boolean(fn(f32, f32) -> bool),
    CharSet(fn(f32, f32) -> char),
}

#[allow(dead_code)]
pub enum ScreenScale {
    Absolute,
    Relative(f32),
}

pub struct Screen {
    function: MapFunction,
    x_range: (isize, isize),
    y_range: (isize, isize),
    width: usize,
    height: usize,
}

impl Screen {
    pub fn new(x_range: (isize, isize), y_range: (isize, isize), function: MapFunction) -> Self {
        let mut x_range = x_range;
        let mut y_range = y_range;

        if x_range.0 > x_range.1 {
            std::mem::swap(&mut x_range.0, &mut x_range.1);
        }

        if y_range.0 > y_range.1 {
            std::mem::swap(&mut y_range.0, &mut y_range.1);
        }

        let width = x_range.1 - x_range.0;
        let height = y_range.1 - y_range.0;

        return Self {
            function,
            x_range,
            y_range,
            width: width as usize,
            height: height as usize,
        };
    }

    pub fn print(
        &self,
        screen_width: usize,
        screen_height: usize,
        screen_scale_x: ScreenScale,
        screen_scale_y: ScreenScale,
        bg_char: char,
        fg_char: char,
    ) {
        let mut screen = Vec::new();

        for _ in 0..screen_height {
            let mut temp = Vec::new();
            for _ in 0..screen_width {
                temp.push(bg_char);
            }
            screen.push(temp);
        }

        let x_scale = (self.width as f32 / screen_width as f32)
            / match screen_scale_x {
                ScreenScale::Absolute => 1.0,
                ScreenScale::Relative(scale) => scale.abs(),
            };

        let y_scale = (self.height as f32 / screen_height as f32)
            / match screen_scale_y {
                ScreenScale::Absolute => 1.0,
                ScreenScale::Relative(scale) => scale.abs(),
            };

        for y_idx in 0..screen_height {
            for x_idx in 0..screen_width {
                // Debugged by helpful helper
                let x = self.x_range.0 as f32 + x_idx as f32 * x_scale;
                let y = self.y_range.0 as f32 + y_idx as f32 * y_scale;

                screen[y_idx][x_idx] = match self.function {
                    MapFunction::Boolean(function) => {
                        if (function)(x, y) {
                            fg_char
                        } else {
                            bg_char
                        }
                    }
                    MapFunction::CharSet(function) => (function)(x, y),
                };
            }
        }

        screen.reverse();

        // "\x1bc" clears the screen
        print!("\x1bc");

        match self.function {
            MapFunction::Boolean(_) => {}
            MapFunction::CharSet(_) => {
                println!("Note: fg-/bg-character may be overridden by function charset")
            }
        }

        for row in screen {
            for character in row {
                print!("{}", character);
            }
            println!();
        }
    }

    pub fn dimensions(&self) -> (usize, usize) {
        return (self.width, self.height);
    }
}
