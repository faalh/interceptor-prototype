use crate::math::vec3::Vec3;
use crate::simulation::engine::Engine;
use crate::simulation::engine_control::{EngineControl, ThrustCommand};
use crate::simulation::fuel_tank::FuelTank;

const MAX_BURN_STEP: f64 = 0.1;

#[derive(Debug, PartialEq, Clone)]
pub struct ShipState {
    position: Vec3,
    velocity: Vec3,
    dry_mass: f64,
    fuel_tank: FuelTank,
    engine: Engine,
    engine_control: EngineControl,
}

impl Default for ShipState {
    fn default() -> Self {
        Self {
            position: Vec3::default(),
            velocity: Vec3::default(),
            dry_mass: 10000.0,
            fuel_tank: FuelTank::default(),
            engine: Engine::default(),
            engine_control: EngineControl::default(),
        }
    }
}

impl ShipState {
    pub fn new(
        position: Vec3,
        velocity: Vec3,
        dry_mass: f64,
        tank: FuelTank,
        engine: Engine,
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
            engine,
            engine_control: EngineControl::default(),
        })
    }

    pub fn engine(&self) -> &Engine {
        &self.engine
    }

    pub fn engine_control(&self) -> &EngineControl {
        &self.engine_control
    }

    pub fn set_engine_control(&mut self, control: EngineControl) {
        self.engine_control = control;
    }

    pub fn advance(&mut self, force: &Vec3, dt: f64) {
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

    fn execute_burn(
        &mut self,
        command: &ThrustCommand,
        duration: f64,
        expected_fuel_remain: f64,
    ) -> Result<(), &'static str> {
        let force = self.engine.force_for_command(command);
        let fuel_flow = self.engine.fuel_flow_for_command(command);

        let mut remaining_time = duration;
        while remaining_time > 0.0 {
            let dt = remaining_time.min(MAX_BURN_STEP);
            let remaining_fuel = self.fuel_tank.remaining();
            let allowed_to_consume = remaining_fuel - expected_fuel_remain;
            let fuel_per_burn = if remaining_time <= MAX_BURN_STEP {
                allowed_to_consume
            } else {
                self.engine.fuel_needed(dt)?.min(allowed_to_consume)
            };

            self.advance(&force, dt);
            self.fuel_tank.consume(fuel_per_burn)?;

            remaining_time -= dt;
        }

        Ok(())
    }

    pub fn burn_engine(&mut self, direction: &Vec3, burn_time: f64) -> Result<(), &'static str> {
        if burn_time == 0.0 {
            return Ok(());
        }

        if !burn_time.is_finite() || burn_time < 0.0 {
            return Err("burn time must be finite and non-negative");
        }

        let force = self
            .engine
            .force_vector(direction)
            .ok_or("invalid engine direction")?;

        let total_fuel = self.engine.fuel_needed(burn_time)?;
        if !self.fuel_tank.can_consume(total_fuel) {
            return Err("not enough fuel");
        }

        let mut remaining_time = burn_time;
        let expected_fuel_remain = self.fuel_tank.remaining() - total_fuel;
        while remaining_time > 0.0 {
            let dt = remaining_time.min(MAX_BURN_STEP);
            let remaining_fuel = self.fuel_tank.remaining();
            let allowed_to_consume = remaining_fuel - expected_fuel_remain;
            let fuel_per_burn = if remaining_time <= MAX_BURN_STEP {
                allowed_to_consume
            } else {
                self.engine.fuel_needed(dt)?.min(allowed_to_consume)
            };

            self.advance(&force, dt);
            self.fuel_tank.consume(fuel_per_burn)?;

            remaining_time -= dt;
        }

        Ok(())
    }

    pub fn available_delta_v(&self) -> Result<f64, &'static str> {
        self.engine.delta_v(self.total_mass(), self.dry_mass)
    }

    pub fn can_achieve_delta_v(&self, delta_v: f64) -> Result<bool, &'static str> {
        let fuel_needed = self.engine.fuel_for_delta_v(self.total_mass(), delta_v)?;

        Ok(self.fuel_tank.can_consume(fuel_needed))
    }

    pub fn position(&self) -> &Vec3 {
        &self.position
    }

    pub fn velocity(&self) -> &Vec3 {
        &self.velocity
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx_eq(a: f64, b: f64, tolerance: f64) -> bool {
        if (a - b).abs() < tolerance {
            return true;
        }
        println!("a: {a}, b: {b}, diff: {}", (a - b).abs());
        false
    }

    fn test_ship() -> ShipState {
        ShipState::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(10.0, 0.0, 0.0),
            10000.0,
            FuelTank::new(1000.0, 500.0).unwrap(),
            Engine::new(10000.0, 20.0).unwrap(),
        )
        .unwrap()
    }

    #[test]
    fn test_ship_default() {
        let expected = ShipState::new(
            Vec3::default(),
            Vec3::default(),
            10000.0,
            FuelTank::default(),
            Engine::default(),
        )
        .unwrap();

        assert_eq!(ShipState::default(), expected);
    }

    #[test]
    fn test_ship_advance() {
        let s1 = ShipState::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(10.0, 0.0, 0.0),
            5000.0,
            FuelTank::new(5000.0, 5000.0).unwrap(),
            Engine::default(),
        );
        assert!(s1.is_ok());
        let mut s1 = s1.unwrap();

        let ftr = Vec3::new(-20000.0, 40000.0, 0.0);
        let dt = 2.0;
        s1.advance(&ftr, dt);
        assert_eq!(s1.position, Vec3::new(16.0, 8.0, 0.0));
        assert_eq!(s1.velocity, Vec3::new(6.0, 8.0, 0.0));

        let s1 = ShipState::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(10.0, 0.0, 0.0),
            0.0,
            FuelTank::new(1000.0, 500.0).unwrap(),
            Engine::default(),
        );
        assert!(s1.is_err());

        let s1 = ShipState::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(10.0, 0.0, 0.0),
            f64::INFINITY,
            FuelTank::new(1000.0, 500.0).unwrap(),
            Engine::default(),
        );
        assert!(s1.is_err());

        let s1 = ShipState::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(10.0, 0.0, 0.0),
            f64::NAN,
            FuelTank::new(1000.0, 500.0).unwrap(),
            Engine::default(),
        );
        assert!(s1.is_err());
    }

    #[test]
    fn test_ship_getters() {
        let mut s1 = test_ship();

        assert_eq!(s1.total_mass(), 10500.0);
        assert!(s1.fuel_tank.consume(100.0).is_ok());
        assert_eq!(s1.total_mass(), 10400.0);
    }

    #[test]
    fn test_ship_burn_engine() {
        let mut s1 = test_ship();

        assert!(s1.burn_engine(&Vec3::new(0.0, 0.0, 0.0), 2.0).is_err());
        assert_eq!(s1.position, Vec3::new(0.0, 0.0, 0.0));
        assert_eq!(s1.velocity, Vec3::new(10.0, 0.0, 0.0));
        assert_eq!(s1.fuel_tank.remaining(), 500.0);

        assert!(s1.burn_engine(&Vec3::new(3.0, 4.0, 0.0), 30.35).is_err());

        assert_eq!(s1.position, Vec3::new(0.0, 0.0, 0.0));
        assert_eq!(s1.velocity, Vec3::new(10.0, 0.0, 0.0));
        assert_eq!(s1.fuel_tank.remaining(), 500.0);

        assert!(s1.burn_engine(&Vec3::new(3.0, 4.0, 0.0), -10.0).is_err());

        assert_eq!(s1.position, Vec3::new(0.0, 0.0, 0.0));
        assert_eq!(s1.velocity, Vec3::new(10.0, 0.0, 0.0));
        assert_eq!(s1.fuel_tank.remaining(), 500.0);

        assert!(s1.burn_engine(&Vec3::new(3.0, 4.0, 0.0), f64::NAN).is_err());

        assert_eq!(s1.position, Vec3::new(0.0, 0.0, 0.0));
        assert_eq!(s1.velocity, Vec3::new(10.0, 0.0, 0.0));
        assert_eq!(s1.fuel_tank.remaining(), 500.0);

        assert!(s1.burn_engine(&Vec3::new(3.0, 4.0, 0.0), 0.0).is_ok());

        assert_eq!(s1.position, Vec3::new(0.0, 0.0, 0.0));
        assert_eq!(s1.velocity, Vec3::new(10.0, 0.0, 0.0));
        assert_eq!(s1.fuel_tank.remaining(), 500.0);

        s1.burn_engine(&Vec3::new(3.0, 4.0, 0.0), 2.35).unwrap();
        assert!(approx_eq(s1.fuel_tank.remaining(), 500.0 - 47.0, 1e-9));
        assert!(approx_eq(s1.total_mass(), 10500.0 - 47.0, 1e-9));
        assert_ne!(s1.position, Vec3::new(0.0, 0.0, 0.0));
        assert_ne!(s1.velocity, Vec3::new(10.0, 0.0, 0.0));
    }

    #[test]
    fn test_ship_burn_engine_accuracy() {
        let mut s1 = test_ship();

        let initial_mass = s1.total_mass();
        s1.burn_engine(&Vec3::new(1.0, 0.0, 0.0), 2.35).unwrap();
        let final_mass = s1.total_mass();
        let delta_v = s1.engine.delta_v(initial_mass, final_mass).unwrap();
        let actual_delta_v = s1.velocity.length() - 10.0;
        let abs_error = (delta_v - actual_delta_v).abs();
        let rel_error = abs_error / delta_v;

        println!("Analytical delta-v: {delta_v:.9} m/s");
        println!("Numerical delta-v:  {actual_delta_v:.9} m/s");
        println!("Absolute error:    {abs_error:.9} m/s");
        println!("Relative error:    {:.6}%", rel_error * 100.0);

        assert!(
            rel_error < 0.0001,
            "Relative error is too high: {rel_error}"
        );
        assert!((final_mass - 10453.0).abs() < 1e-6);
    }

    #[test]
    fn test_ship_available_delta_v() {
        let mut s1 = ShipState {
            fuel_tank: FuelTank::new(1000.0, 0.0).unwrap(),
            ..test_ship()
        };

        assert_eq!(s1.available_delta_v().unwrap(), 0.0);

        s1.fuel_tank = FuelTank::new(100.0, 100.0).unwrap();
        assert!(approx_eq(s1.available_delta_v().unwrap(), 4.975165, 1e-6));

        s1.fuel_tank = FuelTank::new(1000.0, 500.0).unwrap();
        assert!(approx_eq(s1.available_delta_v().unwrap(), 24.395082, 1e-6));

        s1.fuel_tank = FuelTank::new(1000.0, 1000.0).unwrap();
        assert!(approx_eq(s1.available_delta_v().unwrap(), 47.655090, 1e-6));

        s1.fuel_tank = FuelTank::new(10000.0, 10000.0).unwrap();
        assert!(approx_eq(s1.available_delta_v().unwrap(), 346.573590, 1e-6));
    }

    #[test]
    fn test_ship_can_achieve_delta_v() {
        let mut s1 = test_ship();

        assert!(s1.can_achieve_delta_v(0.0).unwrap());
        assert!(s1.can_achieve_delta_v(10.0).unwrap());
        assert!(s1.can_achieve_delta_v(20.0).unwrap());
        assert!(s1.can_achieve_delta_v(24.39).unwrap());

        assert!(!s1.can_achieve_delta_v(24.40).unwrap());
        assert!(!s1.can_achieve_delta_v(30.00).unwrap());
        assert!(!s1.can_achieve_delta_v(100.00).unwrap());

        assert!(s1.can_achieve_delta_v(-10.00).is_err());
        assert!(s1.can_achieve_delta_v(f64::NAN).is_err());
        assert!(s1.can_achieve_delta_v(f64::INFINITY).is_err());

        // empty tank
        s1.fuel_tank = FuelTank::new(10000.0, 0.0).unwrap();
        assert!(s1.can_achieve_delta_v(0.0).unwrap());
        assert!(!s1.can_achieve_delta_v(10.0).unwrap());

        // mass overflow
        s1.dry_mass = f64::MAX;
        s1.fuel_tank = FuelTank::new(f64::MAX, f64::MAX).unwrap();
        assert!(s1.can_achieve_delta_v(0.0).is_err());
    }

    #[test]
    fn test_ship_delta_v_budget_after_burn() {
        let mut s1 = test_ship();

        let initial_mass = s1.total_mass();
        let initial_delta_v_budget = s1.available_delta_v().unwrap();

        s1.burn_engine(&Vec3::new(1.0, 0.0, 0.0), 2.35).unwrap();

        let final_mass = s1.total_mass();
        let delta_v_spent = s1.engine().delta_v(initial_mass, final_mass).unwrap();
        let delta_v_budget_left = s1.available_delta_v().unwrap();

        assert!(approx_eq(final_mass, 10453.0, 1e-6));
        assert!(delta_v_spent > 0.0);
        assert!(delta_v_budget_left < initial_delta_v_budget);

        assert!(approx_eq(
            initial_delta_v_budget,
            delta_v_spent + delta_v_budget_left,
            1e-6
        ));
    }

    #[test]
    fn test_ship_burn_all_fuel() {
        let mut ship = ShipState {
            fuel_tank: FuelTank::new(1000.0, 20.0).unwrap(),
            engine: Engine::new(10000.0, 20.0).unwrap(),
            ..test_ship()
        };

        let result = ship.burn_engine(&Vec3::new(1.0, 0.0, 0.0), 1.0);

        println!("Result: {result:?}");
        println!("Ship: {ship:#?}");

        assert!(result.is_ok());
        assert_eq!(ship.fuel_tank.remaining(), 0.0);
    }

    #[test]
    fn test_ship_clone() {
        let s1 = test_ship();

        let mut s2 = s1.clone();

        assert_eq!(s1, s2);

        s2.fuel_tank.consume(100.0).unwrap();

        assert_eq!(s1.fuel_tank.remaining(), 500.0);
        assert_eq!(s2.fuel_tank.remaining(), 400.0);

        assert_ne!(s1, s2);
    }

    #[test]
    fn advance_along_z() {
        let mut ship = ShipState::new(
            Vec3::default(),
            Vec3::new(0.0, 0.0, 2.0),
            900.0,
            FuelTank::new(100.0, 100.0).unwrap(),
            Engine::default(),
        )
        .unwrap();
        ship.advance(&Vec3::new(0.0, 0.0, 3000.0), 2.0);
        assert_eq!(ship.position(), &Vec3::new(0.0, 0.0, 10.0));
        assert_eq!(ship.velocity(), &Vec3::new(0.0, 0.0, 8.0));
        assert_eq!(ship.total_mass(), 1000.0);
    }
}
