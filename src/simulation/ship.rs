use crate::math::vec2::Vec2;
use crate::simulation::fuel_tank::FuelTank;

#[derive(Debug, PartialEq)]
pub struct ShipState {
    position: Vec2,
    velocity: Vec2,
    dry_mass: f64,
    fuel_tank: FuelTank,
}

impl ShipState {
    pub fn new(
        position: Vec2,
        velocity: Vec2,
        dry_mass: f64,
        tank: FuelTank,
    ) -> Result<Self, &'static str> {
        if !dry_mass.is_finite() || dry_mass <= 0.0 {
            return Err("ship should have some finite positive mass");
        }
        Ok(Self {
            position,
            velocity,
            dry_mass,
            fuel_tank: tank,
        })
    }

    pub fn advance(&mut self, force: &Vec2, dt: f64) {
        let acceleration = force.scale(1.0 / self.total_mass());

        let displacement = self
            .velocity
            .scale(dt)
            .add(&acceleration.scale(0.5 * dt.powi(2)));

        self.position = self.position.add(&displacement);
        self.velocity = self.velocity.add(&acceleration.scale(dt));
    }

    pub fn total_mass(&self) -> f64 {
        self.dry_mass + self.fuel_tank.remaining()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ship_advance() {
        let s1 = ShipState::new(
            Vec2::new(0.0, 0.0),
            Vec2::new(10.0, 0.0),
            5000.0,
            FuelTank::new(5000.0, 5000.0).unwrap(),
        );
        assert!(s1.is_ok());
        let mut s1 = s1.unwrap();

        let ftr = Vec2::new(-20000.0, 40000.0);
        let dt = 2.0;
        s1.advance(&ftr, dt);
        assert_eq!(s1.position, Vec2::new(16.0, 8.0));
        assert_eq!(s1.velocity, Vec2::new(6.0, 8.0));

        let s1 = ShipState::new(
            Vec2::new(0.0, 0.0),
            Vec2::new(10.0, 0.0),
            0.0,
            FuelTank::new(1000.0, 500.0).unwrap(),
        );
        assert!(s1.is_err());

        let s1 = ShipState::new(
            Vec2::new(0.0, 0.0),
            Vec2::new(10.0, 0.0),
            f64::INFINITY,
            FuelTank::new(1000.0, 500.0).unwrap(),
        );
        assert!(s1.is_err());

        let s1 = ShipState::new(
            Vec2::new(0.0, 0.0),
            Vec2::new(10.0, 0.0),
            f64::NAN,
            FuelTank::new(1000.0, 500.0).unwrap(),
        );
        assert!(s1.is_err());
    }

    #[test]
    fn test_ship_getters() {
        let mut s1 = ShipState::new(
            Vec2::new(0.0, 0.0),
            Vec2::new(10.0, 0.0),
            10000.0,
            FuelTank::new(1000.0, 500.0).unwrap(),
        )
        .unwrap();
        assert_eq!(s1.total_mass(), 10500.0);

        assert!(s1.fuel_tank.consume(100.0).is_ok());

        assert_eq!(s1.total_mass(), 10400.0);
    }
}
