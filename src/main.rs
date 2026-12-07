use intercept_prototype::math::vec2::Vec2;

fn main() {
    let position = Vec2::new(1000.0, 500.0);
    println!("{position:?}");
    println!("Length: {}", position.length());
}
