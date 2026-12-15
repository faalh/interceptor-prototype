#[derive(Debug, PartialEq, Clone, Default)]
pub struct Vec2 {
    x: f64,
    y: f64,
}

impl Vec2 {
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub fn length(&self) -> f64 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }

    pub fn add(&self, other: &Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y)
    }

    pub fn scale(&self, factor: f64) -> Self {
        Self::new(self.x * factor, self.y * factor)
    }

    pub fn dot(&self, other: &Self) -> f64 {
        self.x * other.x + self.y * other.y
    }

    pub fn normalized(&self) -> Option<Self> {
        let len = self.length();

        if len == 0.0 || !len.is_finite() {
            return None;
        }

        Some(Self::new(self.x / len, self.y / len))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vec2_length() {
        let vec = Vec2::new(3.0, 4.0);
        assert_eq!(vec.length(), 5.0);
    }

    #[test]
    fn test_vec2_add() {
        let vec1 = Vec2::new(1.0, 2.0);
        let vec2 = Vec2::new(3.0, 4.0);
        let result = vec1.add(&vec2);
        assert_eq!(result, Vec2::new(4.0, 6.0));
    }

    #[test]
    fn test_vec2_scale() {
        let vec = Vec2::new(2.0, 3.0);
        let result = vec.scale(2.0);
        assert_eq!(result, Vec2::new(4.0, 6.0));
    }

    #[test]
    fn test_vec2_dot() {
        let vec = Vec2::new(3.0, 4.0);
        let vec_other = Vec2::new(1.0, 2.0);
        let result = vec.dot(&vec_other);
        assert_eq!(result, 11.0);
    }

    #[test]
    fn test_vec2_normalize() {
        let vec = Vec2::new(3.0, 4.0);
        let res = vec.normalized().unwrap();
        assert_eq!(res, Vec2::new(0.6, 0.8));
    }
}
