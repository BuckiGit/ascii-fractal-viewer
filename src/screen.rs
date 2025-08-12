/// A representation of possible graphing functions.
// TODO: Remove Note from README after implementing FnMut-Trait!
#[allow(dead_code)]
pub enum MapFunction {
    /// Evaluates *whether or not* a "pixel" of the screen should be filled.
    ///
    /// Uses the `fg_char` / `bg_char` variables defined in `Screen::print()`.
    Boolean(fn(f32, f32) -> bool),
    /// Evaluates *how* a pixel of the screen should be filled.
    ///
    /// Ignores the `fg_char` / `bg_char` variables defined in `Screen::print()`.
    /// (Using `CharSet` prints a warning above the screen's output)
    CharSet(fn(f32, f32) -> char),
}

/// A representation of a `screen`s scale.
#[allow(dead_code)]
pub enum ScreenScale {
    /// Absolute screen scale, resolves to `1.0_f32`.
    Absolute,
    /// Relative screen scale.
    Relative(f32),
}

/// Screen-to-field mapper.
///
/// Allows to:
/// - *Select* a `field`, an area within the xy-plane, to map calculations to.
/// - *Define* a `function` to control how to map values within the `field`.
/// - *Output* to the terminal, mapping "pixels" of that plane to the `field` according to the `function`.
pub struct Screen {
    /// The function (/ closure), that the screen evaluates upon printing.
    function: MapFunction,
    /// The range along the x-axis in which the screen's function maps values
    ///
    /// Ranges are mapped start- and end-inclusive.
    /// (rounding errors may lead to the end-value being left out).
    x_range: (isize, isize),
    /// The range along the y-axis in which the screen's function maps values
    ///
    /// Ranges are mapped start- and end-inclusive
    /// (rounding errors may lead to the end-value being left out).
    y_range: (isize, isize),
    /// The total width of the screen's field.
    width: usize,
    /// The total height of the screen's field.
    height: usize,
}

impl Screen {
    /// Creates a new screen.
    ///
    /// If not in the form of `(/* smaller */, /* larger */)`, the values of `x_range` and `y_range` will be swapped. (`(1, -1)` becomes `(-1, 1)`)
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

    /// Prints the `screen`.
    ///
    /// while iterating through the "pixels", their position gets mapped onto its field.
    /// Pixels are filled in according to the screen's function.
    ///
    /// If `ScreenScale::Relative` is chosen as the scale, The fields axis are scaled accordingly.
    ///
    /// If `Mapfunction::CharSet` is chosen as the function type, `fg_char` and `bg_char` may be overidden.
    /// (In this case, a warning will be printed above the screen's output)
    ///
    /// # Examples
    /// ```rust
    /// use Mapfunction::Boolean;
    /// use ScreenScale::Absolute;
    ///
    /// let s = Screen::new((-1, 1), (-1, 1), Boolean(|x, y| x == y));
    /// s.print(5, 5, Absolute, Absolute, '-', '#');
    ///
    /// /* Output:
    /// ----#
    /// ---#-
    /// --#--
    /// -#---
    /// #----
    /// */
    /// ```
    ///
    /// Note that `Screen:.print(/* ... */)` erases the current terminal.
    ///
    ///Multiple `print`s will result into only the last one being printed properly.
    /// ```rust
    /// use Mapfunction::CharSet;
    /// use ScreenScale::{Absolute, Relative};
    ///
    /// let s = Screen::new(
    ///     (-1, 1),
    ///     (-1, 1),
    ///     CharSet(|x, y| {
    ///         let char_set = ['#', '+', '-'];
    ///
    ///         if -0.5 < x && x < 0.0 {
    ///             return char_set[0];
    ///         } else if x < -0.5 {
    ///             return char_set[1];
    ///         } else {
    ///             return char_set[2];
    ///         };
    ///     }),
    /// );
    ///
    /// s.print(10, 5, Absolute, Absolute, '-', '#');
    /// // using `ScreenScale::Absolute`, the whole 2*2 area is visible
    /// /* Output:
    /// Note: fg-/bg-character may be overidden by function charset
    /// +++##~~~~~
    /// +++##~~~~~
    /// +++##~~~~~
    /// +++##~~~~~
    /// +++##~~~~~
    /// */
    ///
    /// s.print(10, 5, Relative(5.0), Relative(5.0), '-', '#');
    /// // using `ScreenScale::Relative` with a value > 0 (in this case, 5.0), zooms into the field
    /// // uncovering an x value which is where neither `-0.05 < x` (`&& x < 0.0`) nor `x < -0.05` hold true.
    /// /* Output:
    /// Note: fg-/bg-character may be overidden by function charset
    /// +++++~####
    /// +++++~####
    /// +++++~####
    /// +++++~####
    /// +++++~####
    /// */
    ///
    /// s.print(10, 5, Relative(0.5), Relative(0.5), '-', '#');
    /// // using `ScreenScale::Relative` with a value < 0, zooms out of the field
    /// // the stripe gets thinner and more of the side where `` holds true is shown.
    /// /* Output:
    /// Note: fg-/bg-character may be overidden by function charset
    /// ++#~~~~~~~
    /// ++#~~~~~~~
    /// ++#~~~~~~~
    /// ++#~~~~~~~
    /// ++#~~~~~~~
    ///*/
    /// ```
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
                // Debugged by a friend
                // Original approach was `let # = (#_idx + self.#_range.0 as f32) * #_scale;` (where `#` = `x` or `y`)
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

        screen.reverse(); // Reversing to not print the lines upside-down

        print!("\x1bc"); // "\x1bc" clears the screen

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

    /// Returns the `dimensions` of the screen as `(width, height)`.
    ///
    /// # Examples
    /// ```rust
    /// let s = Screen::new((0, 1), (-1, 1), |_, _| false);
    /// assert_eq!(s.dimensions(), (1, 2)));
    /// ```
    pub fn dimensions(&self) -> (usize, usize) {
        return (self.width, self.height);
    }
}
