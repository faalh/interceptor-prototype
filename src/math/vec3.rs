#[derive(Debug, PartialEq, Clone, Default)]
pub struct Vec3 {
    x: f64,
    y: f64,
    z: f64,
}

impl Vec3 {
    pub fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    pub fn length(&self) -> f64 {
        (self.x.powi(2) + self.y.powi(2) + self.z.powi(2)).sqrt()
    }

    pub fn add(&self, other: &Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y, self.z + other.z)
    }

    pub fn scale(&self, factor: f64) -> Self {
        Self::new(self.x * factor, self.y * factor, self.z * factor)
    }

    pub fn dot(&self, other: &Self) -> f64 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    pub fn normalized(&self) -> Option<Self> {
        let len = self.length();

        if len == 0.0 || !len.is_finite() {
            return None;
        }

        Some(Self::new(self.x / len, self.y / len, self.z / len))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vec3_length_and_normalization() {
        let v = Vec3::new(2.0, -3.0, 6.0);
        assert_eq!(v.length(), 7.0);
        assert_eq!(
            v.normalized(),
            Some(Vec3::new(2.0 / 7.0, -3.0 / 7.0, 6.0 / 7.0))
        );
    }

    #[test]
    fn test_vec3_add_scale_and_dot() {
        let a = Vec3::new(1.0, 2.0, -3.0);
        let b = Vec3::new(4.0, 5.0, 6.0);
        assert_eq!(a.add(&b), Vec3::new(5.0, 7.0, 3.0));
        assert_eq!(a.scale(-2.0), Vec3::new(-2.0, -4.0, 6.0));
        assert_eq!(a.dot(&b), -4.0);
    }

    #[test]
    fn test_vec3_invalid_normalization() {
        assert!(Vec3::default().normalized().is_none());
        for z in [f64::NAN, f64::INFINITY, f64::MAX] {
            assert!(Vec3::new(1.0, 2.0, z).normalized().is_none());
        }
    }
}
