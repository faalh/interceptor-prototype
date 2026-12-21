use crate::math::vec3::Vec3;
use crate::simulation::ship::ShipState;

#[derive(Debug, Default)]
pub struct SimulationWorld {
    time: f64,
    ships: Vec<ShipState>,
}

impl SimulationWorld {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn time(&self) -> f64 {
        self.time
    }

    pub fn ship_count(&self) -> usize {
        self.ships.len()
    }

    pub fn add_ship(&mut self, ship: ShipState) {
        self.ships.push(ship)
    }

    pub fn ships(&self) -> &[ShipState] {
        &self.ships
    }

    pub fn step(&mut self, dt: f64) -> Result<(), &'static str> {
        if dt < 0.0 || !dt.is_finite() {
            return Err("step should be finite and non-negative");
        }

        let new_time = self.time + dt;
        if !new_time.is_finite() {
            return Err("simulation time overflow");
        }

        let zero_force = Vec3::default();

        for ship in &mut self.ships {
            ship.advance(&zero_force, dt);
        }

        self.time = new_time;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::simulation::engine::Engine;
    use crate::simulation::fuel_tank::FuelTank;

    use super::*;

    #[test]
    fn test_world_new() {
        let w1 = SimulationWorld::new();
        assert_eq!(w1.time(), 0.0);
        assert_eq!(w1.ship_count(), 0);
        assert!(w1.ships().is_empty());
    }

    #[test]
    fn test_world_add_ship() {
        let mut w1 = SimulationWorld::new();
        let ship = ShipState::default();

        w1.add_ship(ship.clone());

        assert_eq!(w1.ship_count(), 1);
        assert_eq!(&w1.ships()[0], &ship);
    }

    #[test]
    fn test_world_step() {
        let mut w1 = SimulationWorld::default();
        w1.add_ship(
            ShipState::new(
                Vec3::default(),
                Vec3::new(10.0, 0.0, 0.0),
                10000.0,
                FuelTank::default(),
                Engine::default(),
            )
            .unwrap(),
        );

        w1.add_ship(
            ShipState::new(
                Vec3::new(100.0, 50.0, 0.0),
                Vec3::new(-5.0, 2.0, 0.0),
                10000.0,
                FuelTank::default(),
                Engine::default(),
            )
            .unwrap(),
        );

        w1.step(1.0).unwrap();

        assert_eq!(w1.time(), 1.0);
        assert_eq!(w1.ship_count(), 2);
        assert_eq!(w1.ships()[0].position(), &Vec3::new(10.0, 0.0, 0.0));
        assert_eq!(w1.ships()[0].velocity(), &Vec3::new(10.0, 0.0, 0.0));
        assert_eq!(w1.ships()[1].position(), &Vec3::new(95.0, 52.0, 0.0));
        assert_eq!(w1.ships()[1].velocity(), &Vec3::new(-5.0, 2.0, 0.0));
        assert_eq!(w1.ships()[0].total_mass(), 10500.0);
        assert_eq!(w1.ships()[1].total_mass(), 10500.0);
    }

    #[test]
    fn test_world_step_multiple() {
        let mut w1 = SimulationWorld::default();
        w1.add_ship(
            ShipState::new(
                Vec3::default(),
                Vec3::new(10.0, 0.0, 0.0),
                10000.0,
                FuelTank::default(),
                Engine::default(),
            )
            .unwrap(),
        );

        w1.add_ship(
            ShipState::new(
                Vec3::new(100.0, 50.0, 0.0),
                Vec3::new(-5.0, 2.0, 0.0),
                10000.0,
                FuelTank::default(),
                Engine::default(),
            )
            .unwrap(),
        );

        w1.step(1.0).unwrap();
        w1.step(2.0).unwrap();

        assert_eq!(w1.time(), 3.0);
        assert_eq!(w1.ship_count(), 2);
        assert_eq!(w1.ships()[0].position(), &Vec3::new(30.0, 0.0, 0.0));
        assert_eq!(w1.ships()[0].velocity(), &Vec3::new(10.0, 0.0, 0.0));
        assert_eq!(w1.ships()[1].position(), &Vec3::new(85.0, 56.0, 0.0));
        assert_eq!(w1.ships()[1].velocity(), &Vec3::new(-5.0, 2.0, 0.0));
        assert_eq!(w1.ships()[0].total_mass(), 10500.0);
        assert_eq!(w1.ships()[1].total_mass(), 10500.0);
    }

    #[test]
    fn test_world_step_invalid() {
        let mut w1 = SimulationWorld::default();
        w1.add_ship(
            ShipState::new(
                Vec3::default(),
                Vec3::new(10.0, 0.0, 0.0),
                10000.0,
                FuelTank::default(),
                Engine::default(),
            )
            .unwrap(),
        );

        assert!(w1.step(-1.0).is_err());
        assert!(w1.step(f64::NAN).is_err());
        assert!(w1.step(f64::INFINITY).is_err());

        assert_eq!(w1.time(), 0.0);
        assert_eq!(w1.ship_count(), 1);
        assert_eq!(w1.ships()[0].position(), &Vec3::default());
        assert_eq!(w1.ships()[0].velocity(), &Vec3::new(10.0, 0.0, 0.0));
        assert_eq!(w1.ships()[0].total_mass(), 10500.0);
    }

    #[test]
    fn test_world_step_overflow() {
        let mut w1 = SimulationWorld {
            time: f64::MAX,
            ..Default::default()
        };

        assert!(w1.step(f64::MAX).is_err());
        assert_eq!(w1.time(), f64::MAX);
    }

    #[test]
    fn test_world_step_zero() {
        let mut w1 = SimulationWorld::default();

        let s1 = ShipState::new(
            Vec3::default(),
            Vec3::new(10.0, 0.0, 0.0),
            10000.0,
            FuelTank::default(),
            Engine::default(),
        )
        .unwrap();

        let inial_ship_state = s1.clone();

        w1.add_ship(s1);

        assert!(w1.step(0.0).is_ok());
        assert_eq!(w1.time(), 0.0);

        assert_eq!(&w1.ships()[0], &inial_ship_state);
    }

    #[test]
    fn test_world_step_empty() {
        let mut w1 = SimulationWorld::default();

        assert!(w1.step(1.0).is_ok());
        assert_eq!(w1.time(), 1.0);
        assert_eq!(w1.ship_count(), 0);
    }
}
