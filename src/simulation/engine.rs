use crate::math::vec2::Vec2;

#[derive(Debug, PartialEq)]
pub struct Engine {
    thrust: f64,
    fuel_flow_rate: f64,
}

impl Engine {
    pub fn new(thrust: f64, fuel_flow_rate: f64) -> Result<Self, &'static str> {
        if thrust <= 0.0 || !thrust.is_finite() {
            return Err("engine shouold have non-negative finite trust");
        }
        if fuel_flow_rate <= 0.0 || !fuel_flow_rate.is_finite() {
            return Err("engine shouold have non-negative finite fuel rate");
        }

        Ok(Self {
            thrust,
            fuel_flow_rate,
        })
    }

    pub fn fuel_needed(&self, burn_time: f64) -> Result<f64, &'static str> {
        if burn_time < 0.0 || !burn_time.is_finite() {
            return Err("butn time must be finite and non-negative");
        }

        let res = self.fuel_flow_rate * burn_time;
        if !res.is_finite() {
            return Err("requested burn time requires infinite fuel");
        }

        Ok(res)
    }

    pub fn force_vector(&self, direction: &Vec2) -> Option<Vec2> {
        let norm = direction.normalized()?;

        Some(norm.scale(self.thrust))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_engine() {
        assert!(Engine::new(0.0, 100.0).is_err());
        assert!(Engine::new(-100000.0, 100.0).is_err());
        assert!(Engine::new(f64::INFINITY, 1.0).is_err());
        assert!(Engine::new(1.0, f64::INFINITY).is_err());
        let eng = Engine::new(10000.0, 20.0).unwrap();
        assert_eq!(eng.fuel_needed(10.0).unwrap(), 200.0);
        assert!(eng.fuel_needed(-10.0).is_err());
        assert_eq!(
            eng.force_vector(&Vec2::new(3.0, 4.0)).unwrap(),
            Vec2::new(6000.0, 8000.0)
        );
        assert!(eng.force_vector(&Vec2::new(0.0, 0.0)).is_none())
    }
}
