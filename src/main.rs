use intercept_prototype::math::vec3::Vec3;

fn main() {
    let position = Vec3::new(1000.0, 500.0, 0.0);
    println!("{position:?}");
    println!("Length: {}", position.length());
}
