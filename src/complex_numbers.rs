#![allow(unused)]

#[derive(Debug)]
pub struct ComplexNumber {
    a: f32,
    bi: f32,
}

impl ComplexNumber {
    pub fn new(a: f32, bi: f32) -> Self {
        return Self { a, bi };
    }

    pub fn set_a(&mut self, a: f32) {
        self.a = a;
    }

    pub fn get_a(&self) -> f32 {
        return self.a;
    }

    pub fn set_bi(&mut self, bi: f32) {
        self.bi = bi;
    }

    pub fn get_bi(&self) -> f32 {
        return self.bi;
    }

    pub fn add(&self, other: ComplexNumber) -> ComplexNumber {
        return ComplexNumber::new(self.a + other.a, self.bi + other.bi);
    }

    pub fn sub(&self, other: ComplexNumber) -> ComplexNumber {
        return ComplexNumber::new(self.a - other.a, self.bi - other.bi);
    }

    pub fn mul(&self, other: ComplexNumber) -> ComplexNumber {
        let a = self.a * other.a - self.bi * other.bi;
        let bi = self.a * other.bi + self.bi * other.a;
        return ComplexNumber::new(a, bi);
    }

    pub fn sqr(&self) -> ComplexNumber {
        let a = self.a * self.a - self.bi * self.bi;
        let bi = self.a * self.bi + self.bi * self.a;
        return ComplexNumber::new(a, bi);
    }

    pub fn div(&self, other: ComplexNumber) -> ComplexNumber {
        let a = (self.a * other.a + self.bi * other.bi) / (other.a * other.a + other.bi * other.bi);
        let bi =
            (self.bi * other.a - self.a * other.bi) / (other.a * other.a + other.bi * other.bi);
        return ComplexNumber::new(a, bi);
    }

    pub fn mag(&self) -> f32 {
        return (self.a * self.a + self.bi * self.bi).sqrt();
    }
}
