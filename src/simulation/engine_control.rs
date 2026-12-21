use crate::math::vec3::Vec3;
#[derive(Debug, Clone, PartialEq)]
pub struct ThrustCommand {
    direction: Vec3,
    throttle: f64,
}

impl ThrustCommand {
    pub fn new(direction: Vec3, throttle: f64) -> Result<Self, &'static str> {
        if !throttle.is_finite() || throttle <= 0.0 || throttle > 1.0 {
            return Err("Throttle must be finite and in range (0, 1]");
        }

        let normalized_direction = direction
            .normalized()
            .ok_or("Direction vector cannot be zero or non-finite")?;

        Ok(Self {
            direction: normalized_direction,
            throttle,
        })
    }

    pub fn direction(&self) -> &Vec3 {
        &self.direction
    }

    pub fn throttle(&self) -> f64 {
        self.throttle
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub enum EngineControl {
    #[default]
    Off,
    Thrust(ThrustCommand),
}

impl EngineControl {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_active(&self) -> bool {
        matches!(self, Self::Thrust(_))
    }

    pub fn throttle(&self) -> Option<f64> {
        match self {
            Self::Off => None,
            Self::Thrust(thrust_command) => Some(thrust_command.throttle()),
        }
    }

    pub fn direction(&self) -> Option<&Vec3> {
        match self {
            Self::Off => None,
            Self::Thrust(thrust_command) => Some(thrust_command.direction()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_thrust_command_new_valid() {
        let direction = Vec3::new(1.0, 0.0, 0.0);
        let throttle = 0.5;
        let thrust_command = ThrustCommand::new(direction.clone(), throttle).unwrap();

        assert_eq!(thrust_command.direction(), &direction);
        assert_eq!(thrust_command.throttle(), throttle);
    }

    #[test]
    fn test_thrust_command_new_invalid_throttle() {
        let direction = Vec3::new(1.0, 0.0, 0.0);
        let invalid_throttles = [-1.0, 0.0, 1.5, f64::NAN, f64::INFINITY];

        for &throttle in &invalid_throttles {
            let result = ThrustCommand::new(direction.clone(), throttle);
            assert!(result.is_err());
        }
    }

    #[test]
    fn test_thrust_command_new_invalid_direction() {
        let invalid_directions = [
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(f64::NAN, 1.0, 0.0),
            Vec3::new(1.0, f64::INFINITY, 0.0),
        ];
        let throttle = 0.5;

        for direction in &invalid_directions {
            let result = ThrustCommand::new(direction.clone(), throttle);
            assert!(result.is_err());
        }
    }

    #[test]
    fn test_thrust_command_normalization() {
        let command = ThrustCommand::new(Vec3::new(3.0, 4.0, 0.0), 1.0).unwrap();

        assert_eq!(command.direction(), &Vec3::new(0.6, 0.8, 0.0));
        assert_eq!(command.throttle(), 1.0);
    }

    #[test]
    fn test_engine_control_default() {
        let ec1 = EngineControl::default();
        assert!(matches!(ec1, EngineControl::Off))
    }

    #[test]
    fn test_engine_control_off() {
        let ec1 = EngineControl::new();

        assert!(!ec1.is_active());
        assert!(ec1.throttle().is_none());
        assert!(ec1.direction().is_none());
    }

    #[test]
    fn test_engine_control_thrust() {
        let thrust_command = ThrustCommand::new(Vec3::new(1.0, 0.0, 0.0), 0.5).unwrap();
        let ec1 = EngineControl::Thrust(thrust_command);

        assert!(ec1.is_active());
        assert_eq!(ec1.throttle(), Some(0.5));
        assert_eq!(ec1.direction(), Some(&Vec3::new(1.0, 0.0, 0.0)));
    }
}
