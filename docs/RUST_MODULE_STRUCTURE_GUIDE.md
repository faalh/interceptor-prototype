# Как разделить текущий Rust-проект на модули

Это пошаговая инструкция для текущего проекта `intercept-prototype`. Она рассчитана на ситуацию, когда `Vec2`, `ShipState`, `FuelTank`, `Engine` и все тесты пока лежат в одном `src/main.rs`.

## 1. Целевая структура

```text
intercept-prototype/
├── Cargo.toml
├── Cargo.lock
└── src/
    ├── main.rs
    ├── lib.rs
    ├── math.rs
    ├── math/
    │   └── vec2.rs
    ├── simulation.rs
    └── simulation/
        ├── engine.rs
        ├── fuel_tank.rs
        └── ship.rs
```

**Почему так:** математика — отдельная область; `Engine`, `FuelTank` и `ShipState` — части симуляции. `main.rs` отвечает за запуск, а библиотечная часть содержит переиспользуемое ядро игры.

На этом этапе не нужны отдельные Cargo packages, workspace или Bevy.

## 2. Что такое crate, module и file

- **Package** — проект Cargo с `Cargo.toml`.
- **Crate** — единица компиляции Rust. В типичном package могут быть библиотечный crate (`src/lib.rs`) и исполняемый crate (`src/main.rs`).
- **Module** — логическая область имён, которая группирует код и управляет доступом.
- **File** — физическое место хранения кода. Само наличие файла не объявляет его модулем: модуль надо подключить через `mod`.

Rust Book: https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html

## 3. Сначала объявляем дерево модулей

Создай файлы и каталоги из целевой структуры. Сначала можно оставить файлы с минимальным содержимым.

`src/lib.rs`:

```rust
pub mod math;
pub mod simulation;
```

Это корень библиотечного crate. Он сообщает компилятору, что у библиотеки есть два верхнеуровневых публичных модуля.

`src/math.rs`:

```rust
pub mod vec2;
```

Этот файл объявляет вложенный модуль `math::vec2`. Его содержимое будет лежать в `src/math/vec2.rs`.

`src/simulation.rs`:

```rust
pub mod engine;
pub mod fuel_tank;
pub mod ship;
```

Он объявляет три вложенных модуля, лежащих в каталоге `src/simulation/`.

Запомни: `mod` объявляет модуль; `pub` делает этот модуль доступным из внешнего относительно него модуля. `use` только сокращает путь к уже объявленному элементу — сам по себе файл или модуль он не подключает.

## 4. Переноси типы по одному

### `src/math/vec2.rs`

Перенеси сюда `Vec2` и его `impl`. Сделай сам тип и методы, которые нужны другим модулям, публичными:

```rust
#[derive(Debug, PartialEq)]
pub struct Vec2 {
    x: f64,
    y: f64,
}

impl Vec2 {
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub fn length(&self) -> f64 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }

    pub fn add(&self, other: &Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y)
    }

    pub fn scale(&self, factor: f64) -> Self {
        Self::new(self.x * factor, self.y * factor)
    }

    pub fn dot(&self, other: &Self) -> f64 {
        self.x * other.x + self.y * other.y
    }

    pub fn normalized(&self) -> Option<Self> {
        let len = self.length();
        if len == 0.0 || !len.is_finite() {
            return None;
        }
        Some(Self::new(self.x / len, self.y / len))
    }
}
```

Обрати внимание: `Vec2` и его методы объявлены `pub`, а `x` и `y` оставлены приватными. Это намеренно.

### Важная демонстрация приватности

Пока все типы лежали в одном `main.rs`, они находились в одной области модуля, поэтому `ShipState` мог обращаться к `self.velocity.x` и `self.velocity.y`.

После переноса `Vec2` в `math::vec2`, а `ShipState` в соседний модуль `simulation::ship`, прямой доступ к приватным `x` и `y` перестанет компилироваться.

Не исправляй это автоматическим добавлением `pub` к каждому полю. Лучше использовать публичные операции самого вектора. Это сохраняет инкапсуляцию: другие модули могут складывать и масштабировать векторы, не зная, как они внутри хранят координаты.

## 5. Переноси остальные типы

### `src/simulation/fuel_tank.rs`

Перенеси `FuelTank` и его `impl`. Объяви `pub struct FuelTank`; методы, используемые из других модулей, объяви `pub fn`. Поля `capacity` и `remaining` оставь приватными.

### `src/simulation/engine.rs`

Перенеси `Engine` и его `impl`. В начале файла импортируй вектор:

```rust
use crate::math::vec2::Vec2;
```

Объяви `pub struct Engine` и публичные методы `new`, `fuel_needed`, `force_vector`. Поля двигателя оставь приватными.

### `src/simulation/ship.rs`

В начале файла понадобятся импорты:

```rust
use crate::math::vec2::Vec2;
use crate::simulation::fuel_tank::FuelTank;
```

Перенеси `ShipState` и его `impl`. Тип и методы, доступные вызывающему коду, объяви `pub`.

## 6. Перепиши `ShipState::advance()` без доступа к x и y

После разделения модулей `ShipState` не должен напрямую читать или менять закрытые поля `Vec2`. Вместо этого используй `Vec2::scale()` и `Vec2::add()`.

Для текущей модели постоянного ускорения логика может быть такой:

```rust
let acceleration = force.scale(1.0 / self.total_mass());

let displacement = self
    .velocity
    .scale(dt)
    .add(&acceleration.scale(0.5 * dt.powi(2)));

self.position = self.position.add(&displacement);
self.velocity = self.velocity.add(&acceleration.scale(dt));
```

Почему порядок важен:
1. `displacement` рассчитывается из старой скорости и ускорения.
2. Затем обновляется положение.
3. Затем обновляется скорость.

Здесь также исправляется известная физическая недоработка: ускорение рассчитывается от полной массы корабля, включая оставшееся топливо. Это означает, что тест движения надо пересчитать с учётом полной массы. Не копируй старые ожидаемые значения, если общая масса не равна прежней массе в тесте.

Для простого переноса кода можно сначала временно сохранить старую формулу, а затем отдельно внести физическое исправление. Но в итоговой версии перед интеграцией двигателя должна использоваться `total_mass()`.

## 7. Unit-тесты

Перемести тесты рядом с тестируемым кодом:

- тесты `Vec2` — в `src/math/vec2.rs`;
- тесты `FuelTank` — в `src/simulation/fuel_tank.rs`;
- тесты `Engine` — в `src/simulation/engine.rs`;
- тесты `ShipState` — в `src/simulation/ship.rs`.

Шаблон в конце соответствующего файла:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_test() {
        // arrange, act, assert
    }
}
```

`use super::*;` импортирует содержимое родительского модуля в модуль тестов. Unit-тесты внутри дочернего `tests` могут тестировать приватные элементы родительского модуля.

Позже можно добавить integration tests в отдельную папку `tests/` в корне package. Они проверяют публичный API так, как его использовал бы внешний потребитель библиотеки. Сейчас это необязательно.

## 8. Что должно остаться в `main.rs`

`main.rs` должен стать тонким исполняемым файлом: импортировать нужные публичные типы из библиотеки и запускать демонстрацию. Пример для package name `intercept-prototype`:

```rust
use intercept_prototype::math::vec2::Vec2;

fn main() {
    let position = Vec2::new(1000.0, 500.0);
    println!("{position:?}");
    println!("Length: {}", position.length());
}
```

**Проверь `Cargo.toml`:** имя библиотеки в пути обычно получается из `[package].name`, где дефисы заменяются на подчёркивания. Если имя package отличается от `intercept-prototype`, используй правильное имя в `use`.

## 9. Команды проверки

После каждого небольшого этапа запускай:

```bash
cargo fmt
cargo test
cargo clippy
```

Если что-то не компилируется, исправляй первую ошибку компилятора, затем запускай команды снова. Ошибки вроде `private field`, `module is private`, `unresolved import` — ожидаемая часть освоения модулей; важно понимать, какое правило вызвало их.

Когда всё перенесено и тесты проходят, сделай Git commit с понятным сообщением, например:

```text
Split code into math and simulation modules
```

## 10. Основные правила для запоминания

- Файл сам по себе не становится модулем: он должен быть объявлен через `mod`.
- `pub mod` открывает модуль; `pub struct` открывает тип; `pub fn` открывает функцию или метод.
- `use` сокращает путь, но не подключает модуль.
- `crate::` начинает путь от корня текущего crate.
- Поля структур приватны по умолчанию.
- Не делай поля публичными только для того, чтобы убрать ошибку компилятора. Сначала подумай, можно ли предоставить нужную операцию методом.
- `main.rs` отвечает за запуск; `lib.rs` содержит повторно используемую логику проекта.
