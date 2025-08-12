#![allow(unused)]

/// A representation of complex numbers.
///
/// Provides various methods to calculate complex numbers.
#[derive(Debug)]
pub struct ComplexNumber {
    /// The real part of the complex number.
    a: f32,
    /// The imaginary part of the complex number.
    bi: f32,
}

impl ComplexNumber {
    /// Creates a new complex number.
    pub fn new(a: f32, bi: f32) -> Self {
        return Self { a, bi };
    }

    /// Sets the parameter `a`.
    ///
    /// # Examples
    /// ```rust
    /// let c = ComplexNumber::new(0.0, 0.0);
    /// c.set_a(1.0);
    /// assert_eq!(c.get_a(), 1.0);
    /// ```
    pub fn set_a(&mut self, a: f32) {
        self.a = a;
    }

    /// Returns the parameter `a`.
    ///
    /// # Examples
    /// ```rust
    /// let c = ComplexNumber::new(1.0, 0.0);
    /// assert_eq!(c.get_a(), 1.0);
    /// ```
    pub fn get_a(&self) -> f32 {
        return self.a;
    }

    /// Sets the parameter `bi`.
    ///
    /// # Examples
    /// ```rust
    /// let c = ComplexNumber::new(0.0, 0.0);
    /// c.set_bi(1.0);
    /// assert_eq!(c.get_bi(), 1.0);
    /// ```
    pub fn set_bi(&mut self, bi: f32) {
        self.bi = bi;
    }

    /// Returns the parameter `bi`.
    ///
    /// # Examples
    /// ```rust
    /// let c = ComplexNumber::new(0.0, 1.0);
    /// assert_eq!(c.get_bi(), 1.0);
    /// ```
    pub fn get_bi(&self) -> f32 {
        return self.bi;
    }

    /// Adds two complex numbers, returning a new one.
    ///
    /// # Examples
    /// ```rust
    /// let c = ComplexNumber::new(1.0, 0.0);
    /// let d = ComplexNumber::new(0.0, 1.0);
    /// assert_eq!(c.add(d), ComplexNumber::new(1.0, 1.0));
    /// ```
    pub fn add(&self, other: ComplexNumber) -> ComplexNumber {
        return ComplexNumber::new(self.a + other.a, self.bi + other.bi);
    }

    /// Subtracts two complex numbers, returning a new one.
    ///
    /// # Examples
    /// ```rust
    /// let c = ComplexNumber::new(1.0, 0.0);
    /// let d = ComplexNumber::new(0.0, 1.0);
    /// assert_eq!(c.sub(d), ComplexNumber::new(1.0, -1.0));
    /// ```
    pub fn sub(&self, other: ComplexNumber) -> ComplexNumber {
        return ComplexNumber::new(self.a - other.a, self.bi - other.bi);
    }

    /// Multiplies two complex numbers, returning a new one.
    ///
    /// # Examples
    /// ```rust
    /// let c = ComplexNumber::new(1.0, 0.0);
    /// let d = ComplexNumber::new(0.0, 1.0);
    /// assert_eq!(c.mul(d), ComplexNumber::new(1.0, -1.0));
    /// ```
    pub fn mul(&self, other: ComplexNumber) -> ComplexNumber {
        let a = self.a * other.a - self.bi * other.bi;
        let bi = self.a * other.bi + self.bi * other.a;
        return ComplexNumber::new(a, bi);
    }

    /// Squares a complex number, returning a new one.
    ///
    /// # Examples
    /// ```rust
    /// let c = ComplexNumber::new(1.0, 2.0);
    /// assert_eq!(c.sqr(), ComplexNumber::new(-3.0, 4.0));
    /// ```
    pub fn sqr(&self) -> ComplexNumber {
        let a = self.a * self.a - self.bi * self.bi;
        let bi = self.a * self.bi + self.bi * self.a;
        return ComplexNumber::new(a, bi);
    }

    /// Divides two complex numbers, returning a new one.
    ///
    /// # Examples
    /// ```rust
    /// let c = ComplexNumber::new(0.0, 1.0);
    /// let d = ComplexNumber::new(1.0, 0.0);
    /// assert_eq!(c.div(d), ComplexNumber::new(0.0, 1.0));
    /// ```
    pub fn div(&self, other: ComplexNumber) -> ComplexNumber {
        let a = (self.a * other.a + self.bi * other.bi) / (other.a * other.a + other.bi * other.bi);
        let bi =
            (self.bi * other.a - self.a * other.bi) / (other.a * other.a + other.bi * other.bi);
        return ComplexNumber::new(a, bi);
    }

    /// Returns the magnitude of the complex number
    ///
    /// (distance between the points `(0, 0)`
    /// and `(a, bi)` in the complex plane).
    ///
    /// # Examples
    /// ```rust
    /// let c = ComplexNumber::new(3.0, 4.0);
    /// assert_eq!(c.mag(), 5.0);
    /// ```
    pub fn mag(&self) -> f32 {
        return (self.a * self.a + self.bi * self.bi).sqrt();
    }

    /// Returns whether or not a complex number equals another.
    ///
    /// # Examples
    /// ```rust
    /// let c = ComplexNumber::new(1.0, 0.0);
    /// let d = ComplexNumber::new(1.0, 0.0);
    /// assert_eq!(c.equ(d), true);
    /// ```
    pub fn equ(&self, other: ComplexNumber) -> bool {
        return self.a == other.a && self.bi == other.bi;
    }
}
