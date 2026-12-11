use crate::math::vec2::Vec2;
use crate::simulation::engine::Engine;
use crate::simulation::fuel_tank::FuelTank;

const MAX_BURN_STEP: f64 = 0.1;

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

        let total_mass = dry_mass + tank.remaining();
        if !total_mass.is_finite() {
            return Err("total ship mass must be finite");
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

    pub fn burn_engine(
        &mut self,
        engine: &Engine,
        direction: &Vec2,
        burn_time: f64,
    ) -> Result<(), &'static str> {
        if burn_time == 0.0 {
            return Ok(());
        }

        if !burn_time.is_finite() || burn_time < 0.0 {
            return Err("burn time must be finite and non-negative");
        }

        let force = engine
            .force_vector(direction)
            .ok_or("invalid engine direction")?;

        let total_fuel = engine.fuel_needed(burn_time)?;
        if !self.fuel_tank.can_consume(total_fuel) {
            return Err("not enough fuel");
        }

        let mut remaining_time = burn_time;
        while remaining_time > 0.0 {
            let dt = remaining_time.min(MAX_BURN_STEP);
            let fuel_per_burn = engine.fuel_needed(dt)?;
            self.advance(&force, dt);
            self.fuel_tank.consume(fuel_per_burn)?;

            remaining_time -= dt;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx_eq(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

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

    #[test]
    fn test_ship_burn_engine() {
        let mut s1 = ShipState::new(
            Vec2::new(0.0, 0.0),
            Vec2::new(10.0, 0.0),
            10000.0,
            FuelTank::new(1000.0, 500.0).unwrap(),
        )
        .unwrap();
        let e1: Engine = Engine::new(10000.0, 20.0).unwrap();

        assert!(s1.burn_engine(&e1, &Vec2::new(0.0, 0.0), 2.0).is_err());
        assert_eq!(s1.position, Vec2::new(0.0, 0.0));
        assert_eq!(s1.velocity, Vec2::new(10.0, 0.0));
        assert_eq!(s1.fuel_tank.remaining(), 500.0);

        assert!(s1.burn_engine(&e1, &Vec2::new(3.0, 4.0), 30.35).is_err());

        assert_eq!(s1.position, Vec2::new(0.0, 0.0));
        assert_eq!(s1.velocity, Vec2::new(10.0, 0.0));
        assert_eq!(s1.fuel_tank.remaining(), 500.0);

        assert!(s1.burn_engine(&e1, &Vec2::new(3.0, 4.0), -10.0).is_err());

        assert_eq!(s1.position, Vec2::new(0.0, 0.0));
        assert_eq!(s1.velocity, Vec2::new(10.0, 0.0));
        assert_eq!(s1.fuel_tank.remaining(), 500.0);

        assert!(s1.burn_engine(&e1, &Vec2::new(3.0, 4.0), f64::NAN).is_err());

        assert_eq!(s1.position, Vec2::new(0.0, 0.0));
        assert_eq!(s1.velocity, Vec2::new(10.0, 0.0));
        assert_eq!(s1.fuel_tank.remaining(), 500.0);

        assert!(s1.burn_engine(&e1, &Vec2::new(3.0, 4.0), 0.0).is_ok());

        assert_eq!(s1.position, Vec2::new(0.0, 0.0));
        assert_eq!(s1.velocity, Vec2::new(10.0, 0.0));
        assert_eq!(s1.fuel_tank.remaining(), 500.0);

        s1.burn_engine(&e1, &Vec2::new(3.0, 4.0), 2.35).unwrap();
        assert!(approx_eq(s1.fuel_tank.remaining(), 500.0 - 47.0));
        assert!(approx_eq(s1.total_mass(), 10500.0 - 47.0));
        assert_ne!(s1.position, Vec2::new(0.0, 0.0));
        assert_ne!(s1.velocity, Vec2::new(10.0, 0.0));
    }

    #[test]
    fn test_ship_burn_engine_accuracy() {
        let mut s1 = ShipState::new(
            Vec2::new(0.0, 0.0),
            Vec2::new(10.0, 0.0),
            10000.0,
            FuelTank::new(1000.0, 500.0).unwrap(),
        )
        .unwrap();
        let e1: Engine = Engine::new(10000.0, 20.0).unwrap();
        let initial_mass = s1.total_mass();
        s1.burn_engine(&e1, &Vec2::new(1.0, 0.0), 2.35).unwrap();
        let final_mass = s1.total_mass();
        let delta_v = e1.delta_v(initial_mass, final_mass).unwrap();
        let actual_delta_v = s1.velocity.length() - 10.0;
        let abs_error = (delta_v - actual_delta_v).abs();
        let rel_error = abs_error / delta_v;

        println!("Analytical delta-v: {delta_v:.9} m/s");
        println!("Numerical delta-v:  {actual_delta_v:.9} m/s");
        println!("Absolute error:    {abs_error:.9} m/s");
        println!("Relative error:    {:.6}%", rel_error * 100.0);

        assert!(rel_error < 0.001, "Relative error is too high: {rel_error}");
        assert!((final_mass - 10453.0).abs() < 1e-6);
    }
}
