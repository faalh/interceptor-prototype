#[derive(Debug, PartialEq)]
struct Vec2 {
    x: f64,
    y: f64,
}

impl Vec2 {
    fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    fn length(&self) -> f64 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }

    fn add(&self, other: &Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y)
    }

    fn scale(&self, factor: f64) -> Self {
        Self::new(self.x * factor, self.y * factor)
    }

    fn dot(&self, other: &Self) -> f64 {
        self.x * other.x + self.y * other.y
    }

    fn normalized(&self) -> Option<Self> {
        let len = self.length();
        
        if len == 0.0 || !len.is_finite() {
            return None
        }

        Some(Self::new(self.x / len, self.y / len))
    }
}

#[derive(Debug, PartialEq)]
struct ShipState {
    position: Vec2,
    velocity: Vec2,
    dry_mass: f64,
    fuel_tank: FuelTank,
}

impl ShipState {
    fn new(position: Vec2, velocity: Vec2, dry_mass: f64, tank: FuelTank) -> Result<Self, &'static str> {
        if !dry_mass.is_finite() || dry_mass <= 0.0 {
            return Err("ship should have some finite positive mass")
        }
        Ok(Self { position, velocity, dry_mass, fuel_tank: tank })
    }

    fn advance(&mut self, force: &Vec2, dt: f64) {
        let v0x = self.velocity.x;
        let v0y = self.velocity.y;

        let acceleration = force.scale(1.0/self.dry_mass);

        self.velocity.x += acceleration.x * dt;
        self.velocity.y += acceleration.y * dt;

        self.position.x += v0x * dt + (acceleration.x * dt.powi(2))/2.0;
        self.position.y += v0y * dt + (acceleration.y * dt.powi(2))/2.0;
    }

    fn total_mass(&self) -> f64 {
        self.dry_mass + self.fuel_tank.remaining()
    }
}

#[derive(Debug, PartialEq)]
struct FuelTank {
    capacity: f64,
    remaining: f64,
}

impl FuelTank {
    fn new(capacity: f64, initial_fuel: f64) -> Result<Self, &'static str> {
        if !capacity.is_finite() || capacity <= 0.0 {
            return Err("fuel tank should have some finite positive capacity")
        }
        if !initial_fuel.is_finite() || initial_fuel < 0.0 {
            return Err("fuel tank can't have negative or inifinite amount of fuel")
        }
        if initial_fuel > capacity {
            return Err("amount of fuel should not exceed tank capacity")
        }

        Ok(Self { capacity, remaining: initial_fuel })
    }

    fn consume(&mut self, amount: f64) -> Result<(), &'static str> {
        if !amount.is_finite() || amount < 0.0{
            return Err("can't consume negative or infinite amount of fulel")
        }
        if amount > self.remaining {
            return Err("not enought fuel")
        }
        
        self.remaining -= amount;
        Ok(())
    }

    fn capacity(&self) -> f64 {
       self.capacity
    }

    fn remaining(&self) -> f64 {
        self.remaining
    }

    fn is_empty(&self) -> bool {
        self.remaining == 0.0
    }
}

fn main() {
    let position = Vec2::new(1000.0, 500.0);
    println!("{position:?}");
    println!("Length: {}", position.length());
    let other_position = Vec2::new(100.0, 200.0);
    let result = position.add(&other_position);
    println!("Result: {:?}", result);
    println!("Scaled: {:?}", position.scale(2.0));
    println!("Dot: {:?}", position.dot(&other_position));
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
        assert_eq!(res, Vec2::new(0.6,0.8));
    }

    #[test]
    fn test_ship_advance() {
        let s1 = ShipState::new(
            Vec2::new(0.0,0.0),
            Vec2::new(10.0,0.0),
            10000.0,
            FuelTank::new(1000.0, 500.0).unwrap(),
        );
        assert!(s1.is_ok());
        let mut s1 = s1.unwrap();

        let ftr = Vec2::new(-20000.0, 40000.0);
        let dt = 2.0;
        s1.advance(&ftr, dt);
        assert_eq!(s1.position, Vec2::new(16.0, 8.0));
        assert_eq!(s1.velocity, Vec2::new(6.0, 8.0));

        let s1 = ShipState::new(
            Vec2::new(0.0,0.0),
            Vec2::new(10.0,0.0),
            0.0,
            FuelTank::new(1000.0, 500.0).unwrap(),
        );
        assert!(s1.is_err());

        let s1 = ShipState::new(
            Vec2::new(0.0,0.0),
            Vec2::new(10.0,0.0),
            f64::INFINITY,
            FuelTank::new(1000.0, 500.0).unwrap(),
        );
        assert!(s1.is_err());

        let s1 = ShipState::new(
            Vec2::new(0.0,0.0),
            Vec2::new(10.0,0.0),
            f64::NAN,
            FuelTank::new(1000.0, 500.0).unwrap(),
        );
        assert!(s1.is_err());
    }

    #[test]
    fn test_ship_getters() {
        let mut s1 = ShipState::new(
        Vec2::new(0.0,0.0),
        Vec2::new(10.0,0.0),
        10000.0,
        FuelTank::new(1000.0, 500.0).unwrap(),
        ).unwrap();
        assert_eq!(s1.total_mass(), 10500.0);

        assert!(s1.fuel_tank.consume(100.0).is_ok());

        assert_eq!(s1.total_mass(), 10400.0);
    }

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
