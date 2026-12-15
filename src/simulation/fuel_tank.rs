#[derive(Debug, PartialEq, Clone)]
pub struct FuelTank {
    capacity: f64,
    remaining: f64,
}

impl Default for FuelTank {
    fn default() -> Self {
        Self {
            capacity: 1000.0,
            remaining: 500.0,
        }
    }
}

impl FuelTank {
    pub fn new(capacity: f64, initial_fuel: f64) -> Result<Self, &'static str> {
        if !capacity.is_finite() || capacity <= 0.0 {
            return Err("fuel tank should have some finite positive capacity");
        }
        if !initial_fuel.is_finite() || initial_fuel < 0.0 {
            return Err("fuel tank can't have negative or inifinite amount of fuel");
        }
        if initial_fuel > capacity {
            return Err("amount of fuel should not exceed tank capacity");
        }

        Ok(Self {
            capacity,
            remaining: initial_fuel,
        })
    }

    pub fn consume(&mut self, amount: f64) -> Result<(), &'static str> {
        if !self.can_consume(amount) {
            return Err("invalid consume request");
        }

        self.remaining -= amount;
        Ok(())
    }

    pub fn capacity(&self) -> f64 {
        self.capacity
    }

    pub fn remaining(&self) -> f64 {
        self.remaining
    }

    pub fn is_empty(&self) -> bool {
        self.remaining == 0.0
    }

    pub fn can_consume(&self, amount: f64) -> bool {
        if amount.is_finite() && amount >= 0.0 {
            return amount <= self.remaining;
        }

        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_fuel_tank_new() {
        assert!(FuelTank::new(1000.0, 500.0).is_ok());
        assert!(FuelTank::new(1000.0, -500.0).is_err());
        assert!(FuelTank::new(1000.0, 2500.0).is_err());
        assert!(FuelTank::new(f64::NAN, 2500.0).is_err());
        assert!(FuelTank::new(0.0, 0.0).is_err());
        assert!(FuelTank::new(1000.0, f64::NAN).is_err());
    }

    #[test]
    fn test_fuel_tank_can_consume() {
        assert!(FuelTank::new(1000.0, 500.0).unwrap().can_consume(100.0));
        assert!(FuelTank::new(1000.0, 500.0).unwrap().can_consume(500.0));
        assert!(!FuelTank::new(1000.0, 500.0).unwrap().can_consume(600.0));
        assert!(!FuelTank::new(1000.0, 500.0).unwrap().can_consume(-600.0));
        assert!(!FuelTank::new(1000.0, 500.0).unwrap().can_consume(f64::NAN));
        assert!(
            !FuelTank::new(1000.0, 500.0)
                .unwrap()
                .can_consume(f64::INFINITY)
        );
    }

    #[test]
    fn test_fuel_tank_consume() {
        let mut ft = FuelTank::new(1000.0, 500.0).unwrap();
        ft.consume(100.0).unwrap();
        assert_eq!(ft.remaining(), 400.0);

        let res = ft.consume(500.0);
        assert!(res.is_err());
        assert_eq!(ft.remaining(), 400.0);

        let remain = ft.consume(-500.0);
        assert!(remain.is_err());

        ft.consume(400.0).unwrap();
        assert!(ft.is_empty());
    }
}
