#![allow(dead_code)]
use crate::screen::ScreenScale;

/// Helper-macro to generate a Iterationfield with any amout (> 1) of variables.
///
/// Main functionality is to wrap all `var: T = /* Value of T*/` into
///
/// `let var: Shared<T> = shared_from(/* Value of T */);`
///
/// # Examples
/// ```rust
/// iteration_screen_with!(
///     vars: [
///         _a: u8 = 7,
///         _b: bool = false
///         _c: char = 'c',
///     ],
///     rules: (_i) { /* no rules to simplify example */ },
///     screen: _screen {
///         x: (0, 0),
///         y: (0, 0),
///         |_, _, _i| { false },
///     }
/// );
///
/// // expands to:
/// let _a: crate::shared_type::Shared<u8> = crate::shared_type::shared_from(7);
/// let _a: crate::shared_type::Shared<bool> = crate::shared_type::shared_from(false);
/// let _a: crate::shared_type::Shared<char> = crate::shared_type::shared_from('c');
///
/// let mut _screen = crate::iteration_screen::IterationScreen::new(
///     (0, 0), (0, 0), |_, _, _i| { false }, |_i| { /* rules would've went here */ }
/// );
/// ```
#[macro_export]
macro_rules! iteration_screen_with {
    (
        vars: [$( $variable_name: ident : $variable_type: ty = $variable_value: literal  $(,)?)+],
        rules: ($rules_iteration_variable: ident) $screen_rules: block,
        screen: $screen_name: ident {
            x: $screen_x_range: expr,
            y: $screen_y_range: expr,
            $screen_function: expr $(,)?
        }
    ) => {
        $(
            let $variable_name: crate::shared_type::Shared<$variable_type> = crate::shared_type::shared_from($variable_value);
        )+

        let mut $screen_name = crate::iteration_screen::IterationScreen::new(
            $screen_x_range,
            $screen_y_range,
            $screen_function,
            |$rules_iteration_variable| $screen_rules,
        );
    };
}

/// Enum used to match output types for the `IterationScreen`s `function`.
pub enum FunctionType {
    Boolean(bool),
    Charset(char),
}

/// Filter for types that can be used by the `IterationScreen`.
pub trait ValidFunctionType {
    /// Function that maps `self` to a variant of `FunctionType`.
    fn to_enum_value(&self) -> FunctionType;
}

impl ValidFunctionType for bool {
    fn to_enum_value(&self) -> FunctionType {
        return FunctionType::Boolean(self.clone());
    }
}

impl ValidFunctionType for char {
    fn to_enum_value(&self) -> FunctionType {
        return FunctionType::Charset(self.clone());
    }
}

/// Screen-to-field mapper.
///
/// Allows to:
/// - *Select* a `field`, an area within the xy-plane, to map calculations to.
/// - *Define* a `function` to control how to map values within the `field`.
/// - *Define* a `function` to control how to change the mapping-function depending on the current `iteration`.
/// - *Output* to the terminal, mapping "pixels" of that plane to the `field` according to the `function`.
pub struct IterationScreen<F, R, T>
where
    F: FnMut(f32, f32, usize) -> T,
    R: FnMut(usize),
    T: ValidFunctionType,
{
    /// Counter for elapsed iterations, is input for `iteration_rules` and `display`.
    iteration: usize,
    /// The function (/ mutable closure), that the screen evaluates upon printing.
    function: F,
    /// The function that gets evaluated before / after printing and evaluating main function.
    ///
    /// Dictates how to mutate captured variables.
    ///
    /// Input is current `iteration`.
    iteration_rules: R,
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

impl<F, R, T> IterationScreen<F, R, T>
where
    F: FnMut(f32, f32, usize) -> T,
    R: FnMut(usize),
    T: ValidFunctionType,
{
    /// Creates a new `IterationScreen`.
    ///
    /// If not in the form of `(/* smaller */, /* larger */)`, the values of `x_range` and `y_range` will be swapped. (`(1, -1)` becomes `(-1, 1)`)
    pub fn new(
        x_range: (isize, isize),
        y_range: (isize, isize),
        function: F,
        iteration_rules: R,
    ) -> Self {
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
            iteration: 0,
            function,
            iteration_rules,
            x_range,
            y_range,
            width: width as usize,
            height: height as usize,
        };
    }

    /// Iterates the `IterationScreen`, increasing `iteration` by one and evaluating ``iteration_rules`.
    pub fn iterate(&mut self) {
        self.iteration += 1;
        (self.iteration_rules)(self.iteration);
    }

    /// Prints the `IterationScreen`.
    ///
    /// while iterating through the "pixels", their position gets mapped onto its field.
    /// Pixels are filled in according to the screen's function.
    ///
    /// Either before or after printing, according to `iterate_after`, the screen will
    /// iterate, increasing `iterations` by one and evaluate `iteration_rules`.
    ///
    /// If `ScreenScale::Relative` is chosen as the scale, The fields axis are scaled accordingly.
    ///
    /// If `function` returns a char, `fg_char` and `bg_char` may be overidden.
    /// (In this case, a warning will be printed above the screen's output)
    ///
    /// # Examples
    /// ```rust
    /// todo!()
    /// ```
    pub fn print_screen(
        &mut self,
        screen_width: usize,
        screen_height: usize,
        screen_scale_x: ScreenScale,
        screen_scale_y: ScreenScale,
        bg_char: char,
        fg_char: char,
        iterate_after: bool,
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

        if !iterate_after {
            self.iterate();
        }

        for y_idx in 0..screen_height {
            for x_idx in 0..screen_width {
                let x = self.x_range.0 as f32 + x_idx as f32 * x_scale;
                let y = self.y_range.0 as f32 + y_idx as f32 * y_scale;

                screen[y_idx][x_idx] = match (self.function)(x, y, self.iteration).to_enum_value() {
                    FunctionType::Boolean(b) => {
                        if b {
                            fg_char
                        } else {
                            bg_char
                        }
                    }
                    FunctionType::Charset(c) => c,
                };
            }
        }

        screen.reverse(); // Reversing to not print the lines upside-down

        print!("\x1bc"); // "\x1bc" clears the screen

        // Calling `self.function` to re-assert function type
        match (self.function)(0.0, 0.0, self.iteration).to_enum_value() {
            FunctionType::Boolean(_) => {}
            FunctionType::Charset(_) => {
                println!("Note: fg-/bg-character may be overridden by function charset");
            }
        }

        for row in screen {
            for character in row {
                print!("{}", character);
            }
            println!();
        }

        if iterate_after {
            self.iterate();
        }
    }

    /// Returns the `dimensions` of the screen as `(width, height)`.
    ///
    /// # Examples
    /// ```rust
    /// let s = IterationScreen::new((0, 1), (-1, 1), |_, _| false);
    /// assert_eq!(s.dimensions(), (1, 2)));
    /// ```
    pub fn dimensions(&self) -> (usize, usize) {
        return (self.width, self.height);
    }
}
