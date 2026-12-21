use crate::math::vec3::Vec3;
use crate::simulation::engine_control::ThrustCommand;

#[derive(Debug, PartialEq, Clone)]
pub struct Engine {
    thrust: f64,
    fuel_flow_rate: f64,
}

impl Default for Engine {
    fn default() -> Self {
        Self {
            thrust: 10000.0,
            fuel_flow_rate: 20.0,
        }
    }
}

impl Engine {
    pub fn new(thrust: f64, fuel_flow_rate: f64) -> Result<Self, &'static str> {
        if thrust <= 0.0 || !thrust.is_finite() {
            return Err("engine should have positive finite thrust");
        }
        if fuel_flow_rate <= 0.0 || !fuel_flow_rate.is_finite() {
            return Err("engine should have positive finite fuel rate");
        }

        Ok(Self {
            thrust,
            fuel_flow_rate,
        })
    }

    pub fn thrust(&self) -> f64 {
        self.thrust
    }

    pub fn fuel_needed(&self, burn_time: f64) -> Result<f64, &'static str> {
        if burn_time < 0.0 || !burn_time.is_finite() {
            return Err("burn time must be finite and non-negative");
        }

        let res = self.fuel_flow_rate * burn_time;
        if !res.is_finite() {
            return Err("requested burn time requires infinite fuel");
        }

        Ok(res)
    }

    pub fn force_vector(&self, direction: &Vec3) -> Option<Vec3> {
        let norm = direction.normalized()?;

        Some(norm.scale(self.thrust))
    }

    pub fn exhaust_velocity(&self) -> f64 {
        self.thrust / self.fuel_flow_rate
    }

    pub fn delta_v(&self, initial_mass: f64, final_mass: f64) -> Result<f64, &'static str> {
        if !initial_mass.is_finite() || !final_mass.is_finite() {
            return Err("masses must be finite");
        }
        if initial_mass <= 0.0 || final_mass <= 0.0 {
            return Err("masses must be positive");
        }

        if final_mass > initial_mass {
            return Err("final mass must not exceed initial mass");
        }

        if initial_mass == final_mass {
            return Ok(0.0);
        }

        let exhaust_velocity = self.exhaust_velocity();

        if !exhaust_velocity.is_finite() || exhaust_velocity <= 0.0 {
            return Err("exhaust velocity must be finite and positive");
        }

        let delta_v = exhaust_velocity * (initial_mass / final_mass).ln();

        if !delta_v.is_finite() {
            return Err("delta-v is not finite");
        }

        Ok(delta_v)
    }

    pub fn fuel_for_delta_v(&self, initial_mass: f64, delta_v: f64) -> Result<f64, &'static str> {
        if !initial_mass.is_finite() || !delta_v.is_finite() {
            return Err("initial mass and delta-v must be finite");
        }
        if initial_mass <= 0.0 {
            return Err("initial mass must be positive");
        }
        if delta_v < 0.0 {
            return Err("delta-v must be non-negative");
        }

        if delta_v == 0.0 {
            return Ok(0.0);
        }

        let exhaust_velocity = self.exhaust_velocity();

        if !exhaust_velocity.is_finite() || exhaust_velocity <= 0.0 {
            return Err("exhaust velocity must be finite and positive");
        }

        let final_mass = initial_mass * (-delta_v / exhaust_velocity).exp();

        if !final_mass.is_finite() || final_mass <= 0.0 {
            return Err("final mass is not finite or non-positive");
        }

        let fuel_needed = initial_mass - final_mass;

        if !fuel_needed.is_finite() || fuel_needed < 0.0 {
            return Err("fuel needed is not finite or negative");
        }

        Ok(fuel_needed)
    }

    pub fn burn_time_for_delta_v(
        &self,
        initial_mass: f64,
        delta_v: f64,
    ) -> Result<f64, &'static str> {
        let fuel_needed = self.fuel_for_delta_v(initial_mass, delta_v)?;

        let burn_time = fuel_needed / self.fuel_flow_rate;

        if !burn_time.is_finite() {
            return Err("burn time is not finite or negative");
        }

        Ok(burn_time)
    }

    pub fn force_for_command(&self, command: &ThrustCommand) -> Vec3 {
        let actual_thrust = self.thrust * command.throttle();

        command.direction().scale(actual_thrust)
    }

    pub fn fuel_flow_for_command(&self, command: &ThrustCommand) -> f64 {
        self.fuel_flow_rate * command.throttle()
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

    #[test]
    fn test_engine_default() {
        let expected = Engine::new(10000.0, 20.0).unwrap();

        assert_eq!(Engine::default(), expected);
    }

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
            eng.force_vector(&Vec3::new(3.0, 4.0, 0.0)).unwrap(),
            Vec3::new(6000.0, 8000.0, 0.0)
        );
        assert!(eng.force_vector(&Vec3::new(0.0, 0.0, 0.0)).is_none())
    }

    #[test]
    fn test_delta_v() {
        let eng = Engine::new(10000.0, 20.0).unwrap();
        assert!(approx_eq(
            eng.delta_v(10000.0, 9000.0).unwrap(),
            52.680258,
            1e-6
        ));
        assert!(approx_eq(
            eng.delta_v(10000.0, 5000.0).unwrap(),
            346.573590,
            1e-6
        ));
        assert!(approx_eq(
            eng.delta_v(10500.0, 10453.0).unwrap(),
            2.243119,
            1e-6
        ));
        assert!(approx_eq(
            eng.delta_v(15000.0, 10435.0).unwrap(),
            181.442330,
            1e-6
        ));

        assert_eq!(eng.delta_v(10000.0, 10000.0).unwrap(), 0.0);
        assert!(eng.delta_v(10000.0, 15000.0).is_err());
        assert!(eng.delta_v(-10000.0, 5000.0).is_err());
        assert!(eng.delta_v(10000.0, -5000.0).is_err());
        assert!(eng.delta_v(f64::INFINITY, 5000.0).is_err());
        assert!(eng.delta_v(1000.0, f64::INFINITY).is_err());
        assert!(eng.delta_v(f64::MAX, 0.1).is_err());
        assert!(eng.delta_v(0.0, 0.0).is_err());
        assert!(eng.delta_v(-100.0, -100.0).is_err());
        assert!(eng.delta_v(f64::INFINITY, f64::INFINITY).is_err());
        assert!(eng.delta_v(f64::NAN, 5000.0).is_err());
        assert!(eng.delta_v(10000.0, f64::NAN).is_err());
    }

    #[test]
    fn test_fuel_for_delta_v() {
        let eng = Engine::new(10000.0, 20.0).unwrap();

        assert!(eng.fuel_for_delta_v(-10000.0, 5000.0).is_err());
        assert!(eng.fuel_for_delta_v(10000.0, -5000.0).is_err());
        assert!(eng.fuel_for_delta_v(f64::INFINITY, 5000.0).is_err());
        assert!(eng.fuel_for_delta_v(10000.0, f64::INFINITY).is_err());
        assert!(eng.fuel_for_delta_v(0.0, 10.0).is_err());
        assert!(eng.fuel_for_delta_v(0.0, 0.0).is_err());
        assert!(eng.fuel_for_delta_v(f64::NAN, 10.0).is_err());
        assert!(eng.fuel_for_delta_v(10000.0, f64::NAN).is_err());
        assert!(eng.fuel_for_delta_v(10000.0, f64::MAX).is_err());
        assert_eq!(eng.fuel_for_delta_v(10000.0, 0.0).unwrap(), 0.0);

        assert!(approx_eq(
            eng.fuel_for_delta_v(10000.0, 52.680258).unwrap(),
            1000.0,
            1e-5
        ));
        assert!(approx_eq(
            eng.fuel_for_delta_v(10000.0, 346.573590).unwrap(),
            5000.0,
            1e-5
        ));
        assert!(approx_eq(
            eng.fuel_for_delta_v(10500.0, 2.243119).unwrap(),
            47.0,
            1e-5
        ));
        assert!(approx_eq(
            eng.fuel_for_delta_v(15000.0, 181.442330).unwrap(),
            4565.0,
            1e-5
        ));
    }

    #[test]
    fn test_invalid_exhaust_velocity() {
        let eng = Engine::new(f64::MAX, 0.1).unwrap();

        assert!(eng.delta_v(10000.0, 9000.0).is_err());
        assert!(eng.fuel_for_delta_v(10000.0, 10.0).is_err());
    }

    #[test]
    fn test_delta_v_round_trip() {
        let eng = Engine::new(10000.0, 20.0).unwrap();

        let cases = [
            (10000.0, 9000.0),
            (10000.0, 5000.0),
            (10500.0, 10453.0),
            (15000.0, 10435.0),
            (10000.0, 10000.0),
        ];

        for (initial_mass, final_mass) in cases {
            let delta_v = eng.delta_v(initial_mass, final_mass).unwrap();
            let fuel_needed = eng.fuel_for_delta_v(initial_mass, delta_v).unwrap();
            let expected_fuel_needed = initial_mass - final_mass;

            assert!(approx_eq(fuel_needed, expected_fuel_needed, 1e-5));
        }
    }

    #[test]
    fn test_burn_time_for_delta_v() {
        let eng = Engine::new(10000.0, 20.0).unwrap();

        assert!(eng.burn_time_for_delta_v(-10000.0, 5000.0).is_err());
        assert!(eng.burn_time_for_delta_v(10000.0, -5000.0).is_err());
        assert!(eng.burn_time_for_delta_v(f64::INFINITY, 5000.0).is_err());
        assert!(eng.burn_time_for_delta_v(10000.0, f64::INFINITY).is_err());
        assert!(eng.burn_time_for_delta_v(0.0, 10.0).is_err());
        assert!(eng.burn_time_for_delta_v(0.0, 0.0).is_err());
        assert!(eng.burn_time_for_delta_v(f64::NAN, 10.0).is_err());
        assert!(eng.burn_time_for_delta_v(10000.0, f64::NAN).is_err());
        assert!(eng.burn_time_for_delta_v(10000.0, f64::MAX).is_err());

        let burn_time = eng.burn_time_for_delta_v(10000.0, 0.0).unwrap();
        assert!(approx_eq(burn_time, 0.0, 1e-5));

        let burn_time = eng.burn_time_for_delta_v(10000.0, 52.680258).unwrap();
        assert!(approx_eq(burn_time, 50.000000, 1e-5));

        let burn_time = eng.burn_time_for_delta_v(10000.0, 346.573590).unwrap();
        assert!(approx_eq(burn_time, 250.000000, 1e-5));

        let burn_time = eng.burn_time_for_delta_v(10500.0, 2.243119).unwrap();
        assert!(approx_eq(burn_time, 2.350000, 1e-5));

        let burn_time = eng.burn_time_for_delta_v(15000.0, 181.442330).unwrap();
        assert!(approx_eq(burn_time, 228.250000, 1e-5));
    }

    #[test]
    fn test_for_commands() {
        let engine = Engine::new(10000.0, 20.0).unwrap();

        let command = ThrustCommand::new(Vec3::new(3.0, 4.0, 0.0), 0.5).unwrap();

        assert_eq!(command.direction(), &Vec3::new(0.6, 0.8, 0.0));

        let force = engine.force_for_command(&command);
        assert_eq!(force, Vec3::new(3000.0, 4000.0, 0.0));

        let fuel_flow = engine.fuel_flow_for_command(&command);
        assert_eq!(fuel_flow, 10.0)
    }

    #[test]
    fn thrust_in_three_dimensions() {
        let engine = Engine::new(9000.0, 20.0).unwrap();
        let direction = Vec3::new(2.0, -2.0, 1.0);
        assert_eq!(
            engine.force_vector(&direction),
            Some(Vec3::new(6000.0, -6000.0, 3000.0))
        );
        let command = ThrustCommand::new(direction, 0.5).unwrap();
        assert_eq!(
            command.direction(),
            &Vec3::new(2.0 / 3.0, -2.0 / 3.0, 1.0 / 3.0)
        );
        assert_eq!(
            engine.force_for_command(&command),
            Vec3::new(3000.0, -3000.0, 1500.0)
        );
    }
}
