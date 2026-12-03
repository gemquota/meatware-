//! Field-first Meatware alternative.
//! The kernel evolves distributed scalar fields; it has no entity or organism types.

#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    InvalidDimensions,
    InvalidDiffusion,
    InvalidValue,
    OutOfBounds,
}

#[derive(Clone, Debug)]
pub struct ScalarField {
    width: usize,
    height: usize,
    values: Vec<f64>,
}

impl ScalarField {
    pub fn new(width: usize, height: usize, initial: f64) -> Result<Self, Error> {
        if width == 0 || height == 0 || !initial.is_finite() {
            return Err(Error::InvalidDimensions);
        }
        Ok(Self { width, height, values: vec![initial; width * height] })
    }

    fn index(&self, x: usize, y: usize) -> Result<usize, Error> {
        if x >= self.width || y >= self.height { return Err(Error::OutOfBounds); }
        Ok(y * self.width + x)
    }

    pub fn get(&self, x: usize, y: usize) -> Result<f64, Error> {
        Ok(self.values[self.index(x, y)?])
    }

    pub fn set(&mut self, x: usize, y: usize, value: f64) -> Result<(), Error> {
        if !value.is_finite() { return Err(Error::InvalidValue); }
        let i = self.index(x, y)?;
        self.values[i] = value;
        Ok(())
    }

    pub fn dimensions(&self) -> (usize, usize) { (self.width, self.height) }
    pub fn mean(&self) -> f64 {
        self.values.iter().sum::<f64>() / self.values.len() as f64
    }
    pub fn total(&self) -> f64 { self.values.iter().sum() }

    /// Explicit periodic-boundary diffusion. Stability requires 0 <= D*dt <= 1/4.
    pub fn diffuse(&mut self, diffusion: f64, dt: f64) -> Result<(), Error> {
        if !diffusion.is_finite() || !dt.is_finite()
            || diffusion < 0.0 || dt < 0.0 || diffusion * dt > 0.25 {
            return Err(Error::InvalidDiffusion);
        }
        let alpha = diffusion * dt;
        let mut next = self.values.clone();
        for y in 0..self.height {
            for x in 0..self.width {
                let i = y * self.width + x;
                let left = y * self.width + (x + self.width - 1) % self.width;
                let right = y * self.width + (x + 1) % self.width;
                let up = ((y + self.height - 1) % self.height) * self.width + x;
                let down = ((y + 1) % self.height) * self.width + x;
                let laplacian = self.values[left] + self.values[right]
                    + self.values[up] + self.values[down] - 4.0 * self.values[i];
                next[i] = self.values[i] + alpha * laplacian;
            }
        }
        self.values = next;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn periodic_diffusion_preserves_total_mass() {
        let mut field = ScalarField::new(8, 8, 0.0).unwrap();
        field.set(3, 3, 1.0).unwrap();
        let before = field.total();
        field.diffuse(0.2, 0.5).unwrap();
        assert!((field.total() - before).abs() < 1e-12);
    }

    #[test]
    fn diffusion_spreads_a_localised_peak() {
        let mut field = ScalarField::new(8, 8, 0.0).unwrap();
        field.set(3, 3, 1.0).unwrap();
        field.diffuse(0.2, 0.5).unwrap();
        assert!(field.get(3, 3).unwrap() < 1.0);
        assert!(field.get(3, 2).unwrap() > 0.0);
    }

    #[test]
    fn unstable_steps_are_rejected() {
        let mut field = ScalarField::new(2, 2, 0.0).unwrap();
        assert_eq!(field.diffuse(1.0, 1.0), Err(Error::InvalidDiffusion));
    }
}
