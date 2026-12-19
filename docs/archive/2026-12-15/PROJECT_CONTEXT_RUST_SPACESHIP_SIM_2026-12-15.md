# Rust Spaceship Simulator — актуальный контекст

Снимок на 15 декабря 2026. Заменяет прежний CURRENT от 11 декабря. Это контекст для продолжения обучения, не архив репозитория. Основан на присланном коде и обсуждении; компилятор и Git непосредственно не проверялись.

## Цель и метод работы
Симулятор капитана в духе The Expanse: реалистичная ньютоновская физика, капитан задаёт намерения (перехват, сближение, уклонение), планировщик предлагает варианты по времени, Delta-V, расходу, перегрузке, теплу и риску обнаружения. Тактическая неопределённость: задержка света, устаревшие наблюдения, активные сенсоры, слепые зоны за выхлопом, прогноз траекторий, блеф. Первый прототип — два корабля в 2D. Бой позже. Пользователь уверенно знает Go, учит Rust с нуля до уверенного среднего уровня. Пишет код сам; ассистент объясняет понятия, даёт небольшие задания, проверяет код и ошибки. Математику объяснять постепенно с единицами и примерами. Общение по-русски, обычный Markdown и код (интерактивные уроки ранее плохо отображались). Не выдавать целую реализацию задания без запроса.

## Среда и модули
Windows/PowerShell, Cargo package intercept-prototype, edition 2024, без зависимостей на последнем известном этапе. Rust установлен, Git настроен, LF через .gitattributes. Структура:
```
src/
  main.rs
  lib.rs
  math.rs
  math/vec2.rs
  simulation.rs
  simulation/engine.rs
  simulation/fuel_tank.rs
  simulation/ship.rs
  simulation/world.rs
```
lib.rs экспортирует math и simulation; math.rs — vec2; simulation.rs — engine, fuel_tank, ship, world. Внутри библиотеки crate::..., в main.rs intercept_prototype::... .

## Реализованный API
- Vec2: private x,y: f64; new(x,y), length(), add(&Self), scale(f64), dot(&Self), normalized() -> Option<Self>. Нулевой или неконечный модуль отвергается. Default — нулевой вектор. Clone есть; Copy рекомендован, точный derive не проверен.
- FuelTank: private capacity, remaining (кг). new(capacity,initial_fuel) -> Result<Self,&'static str>; consume(amount) -> Result<(),&'static str>; capacity(), remaining(), is_empty(), can_consume(amount). Конечные значения, положительная ёмкость, неотрицательный расход/остаток, остаток <= ёмкости. Default 1000 кг ёмкость, 500 кг остаток. Clone, PartialEq.
- Engine: private thrust, fuel_flow_rate. new(thrust,flow) -> Result<Self,&'static str>, оба конечны и строго положительны; thrust(); fuel_needed(burn_time) -> Result<f64,&'static str>, время конечное неотрицательное, результат конечен; force_vector(&Vec2) -> Option<Vec2> нормализует направление и умножает на тягу. Default 10000 Н, 20 кг/с. Copy/Clone рекомендованы, точный derive не проверен.
- Engine::exhaust_velocity() -> f64 = thrust / fuel_flow_rate; delta_v(initial_mass,final_mass) -> Result<f64,&'static str>; fuel_for_delta_v(initial_mass,delta_v) -> Result<f64,&'static str>; burn_time_for_delta_v(initial_mass,delta_v) -> Result<f64,&'static str>. Все реализованы и протестированы. Массы конечные положительные, final <= initial, равные дают ноль; delta_v конечное неотрицательное; проверяется конечность и положительность скорости истечения для ненулевого манёвра и конечность результата. Обратный расчёт проверяет также положительность конечной массы. Время = расход массы / массовый расход.
- ShipState: private position, velocity, dry_mass, fuel_tank. new(position,velocity,dry_mass,tank) -> Result<Self,&'static str>, сухая масса конечная положительная, сумма масс конечна. total_mass(); position() -> &Vec2; velocity() -> &Vec2; advance(&Vec2,dt) обновляет положение по старой скорости и ускорению, затем скорость; масса постоянна внутри шага. available_delta_v(&Engine) -> Result<f64,&'static str>; can_achieve_delta_v(&Engine,delta_v) -> Result<bool,&'static str>. Default: нулевые положение/скорость, сухая масса 10000 кг, FuelTank::default(). Clone и PartialEq подтверждены тестами. Двигатель пока передаётся отдельно, не хранится в корабле.
- Все пять Default реализованы пользователем, тесты после этого прошли. Vec2 и World — derive Default; для остальных согласованы ручные значения выше. Предпочли прямую инициализацию полей, без unwrap; проверка эквивалентности конструктору рекомендована. Точный код всех Default не прислан.

## Последний принятый burn_engine
```rust
pub fn burn_engine(&mut self, engine: &Engine, direction: &Vec2, burn_time: f64) -> Result<(), &'static str> {
    if burn_time == 0.0 { return Ok(()); }
    if !burn_time.is_finite() || burn_time < 0.0 { return Err("burn time must be finite and non-negative"); }
    let force = engine.force_vector(direction).ok_or("invalid engine direction")?;
    let total_fuel = engine.fuel_needed(burn_time)?;
    if !self.fuel_tank.can_consume(total_fuel) { return Err("not enough fuel"); }
    let mut remaining_time = burn_time;
    let expected_fuel_remain = self.fuel_tank.remaining() - total_fuel;
    while remaining_time > 0.0 {
        let dt = remaining_time.min(MAX_BURN_STEP);
        let remaining_fuel = self.fuel_tank.remaining();
        let allowed_to_consume = remaining_fuel - expected_fuel_remain;
        let fuel_per_burn = if remaining_time <= MAX_BURN_STEP {
            allowed_to_consume
        } else {
            engine.fuel_needed(dt)?.min(allowed_to_consume)
        };
        self.advance(&force, dt);
        self.fuel_tank.consume(fuel_per_burn)?;
        remaining_time -= dt;
    }
    Ok(())
}
```
MAX_BURN_STEP = 0.1 с. Коррекция последнего расхода устранила остаток ~1.7e-12 кг после полного выжигания 500 кг за 25 с. Тесты прошли. Не обещает идеальной численной точности при экстремальных значениях. Старый метод заранее проверяет достаточность топлива на весь манёвр. Для будущего реального мира договорились НЕ делать транзакционный откат: если топливо заканчивается посреди шага, корабль прекращает тягу и движется по инерции остаток шага. Clone нужен для прогнозирования траекторий, а не отката реального мира.

## SimulationWorld — текущий завершённый этап
Последняя реализация (незначительно нормализовано форматирование):
```rust
use crate::simulation::ship::ShipState;
use crate::math::vec2::Vec2;

#[derive(Debug, Default)]
pub struct SimulationWorld {
    time: f64,
    ships: Vec<ShipState>,
}
impl SimulationWorld {
    pub fn new() -> Self { Self::default() }
    pub fn time(&self) -> f64 { self.time }
    pub fn ship_count(&self) -> usize { self.ships.len() }
    pub fn add_ship(&mut self, ship: ShipState) { self.ships.push(ship); }
    pub fn ships(&self) -> &[ShipState] { &self.ships }
    pub fn step(&mut self, dt: f64) -> Result<(), &'static str> {
        if dt < 0.0 || !dt.is_finite() {
            return Err("step should be finite and non-negative");
        }
        let new_time = self.time + dt;
        if !new_time.is_finite() { return Err("simulation time overflow"); }
        let zero_force = Vec2::default();
        for ship in &mut self.ships { ship.advance(&zero_force, dt); }
        self.time = new_time;
        Ok(())
    }
}
```
Мир владеет кораблями, предоставляет read-only slice, общее время увеличивается один раз за шаг. Пока только инерция. Тесты: world_new, world_add_ship, world_step, world_step_multiple, world_step_invalid, world_step_overflow, world_step_zero, world_step_empty. Два корабля: A (0,0), v=(10,0); B (100,50), v=(-5,2). После 1 с позиции (10,0), (95,52); после ещё 2 с (30,0), (85,56); скорости и массы 10500 кг неизменны. Invalid (-1,NaN,inf) не меняет состояние. Zero не меняет состояние. Empty продвигает время. Overflow: два f64::MAX дают inf; исходный тест MAX-1 + 2 не переполнялся из-за округления.
Последнее предупреждение Clippy field_reassign_with_default исправлено пользователем:
```rust
#[test]
fn test_world_step_overflow() {
    let mut w1 = SimulationWorld {
        time: f64::MAX,
        ..Default::default()
    };
    assert!(w1.step(f64::MAX).is_err());
    assert_eq!(w1.time(), f64::MAX);
}
```
Последний вывод Clippy до исправления: одно предупреждение, сборка успешна. Пользователь подтвердил исправление; повторный вывод тестов/Clippy не прислан. Последний выборочный запуск показывал 32 теста до добавления empty; актуальное число не проверено. Рекомендовано cargo fmt, cargo test, cargo clippy --all-targets, git commit -m "Implement simulation world and inertial movement"; факт коммита не подтверждён.

## Изученные Rust и физика
Ownership, move, borrowing, &self/&mut self, NLL, Copy: Clone, Clone глубокого состояния корабля, Option, Result, ?, ok_or, match на базовом уровне, модули, приватность, тесты с допуском. Vec: ptr/len/capacity, push/pop/get/get_mut/remove/swap_remove, move при push, индексирование не позволяет перемещать non-Copy элемент; заимствование конфликтует с push даже при свободной capacity. Срезы &[T], &mut [T], split_at_mut (индекс разделения не включается в левую часть), get_disjoint_mut. iter -> &T, iter_mut -> &mut T, into_iter принадлежащего Vec -> T; for x in &mut vec не копирует корабли. Пользователь правильно ответил на все четыре вопроса про цикл с нулевой силой. Default trait, derive, ручной impl, Self::default, struct update syntax ..Default::default(), поля Copy копируются, остальные перемещаются, Clone не вызывается автоматически.

Физика: a=F/m; v1=v0+a*dt; p1=p0+v0*dt+0.5*a*dt². При постоянном ускорении точное решение. Пример v0=10,a=2,dt=2: перемещение 24 м, v1=14; использование новой скорости в формуле даёт 32 м. При расходе массы ускорение растёт, текущая схема использует начальную массу шага и слегка занижает Delta-V. ve=F/q; dv=ve*ln(m0/m1); m1=m0*exp(-dv/ve); fuel=m0-m1; burn_time=fuel/q. Delta-V — скалярный бюджет, не текущая скорость. Пример 10000 кг сухая масса, 500 кг топлива, F=10000 Н, q=20 кг/с: ve=500 м/с, a0≈0.95238 м/с², запас dv≈24.395082 м/с, полный burn 25 с. За 2.35 с расход 47 кг, аналитический dv 2.243119306, численный 2.242907497, ошибка 0.009443%. Тест round-trip, budget before=spent+remaining, fuel/time inverse, invalid masses/dv, empty tank, clone independent fuel state — ранее прошли.

f64: около 1e16 шаг представимых чисел 2, прибавление 1 к 1e16 округляется обратно (ties to even), даже миллион повторов не помогает. MAX+2 остаётся MAX. is_finite не гарантирует точность. Экстремальный dt может дать dt²=inf и 0*inf=NaN в advance. Пока не усложняем. Позже рассмотреть фиксированный шаг и u64 tick, time=tick as f64*PHYSICS_DT; это предложение, не утверждённое решение. Другие отложенные численные улучшения: hypot, exp_m1, средняя масса шага, защита от непрогресса времени.

## ТОЧКА ПРОДОЛЖЕНИЯ — EngineControl и enum (ещё НЕ реализованы)
После исправления Clippy вернуться к вопросу выбора представления управления двигателем. Два предложенных варианта:
```rust
pub struct EngineControl {
    direction: Vec2,
    throttle: f64,
}
```
или
```rust
pub enum EngineControl {
    Off,
    Thrust { direction: Vec2, throttle: f64 },
}
```
Пользователь ещё не выбрал вариант. Сначала спросить, какой кажется удачнее и почему; объяснить enum с данными, match, моделирование состояний, затем дать маленькое самостоятельное задание. Не считать enum утверждённым. Engine — характеристики, EngineControl — команда, World — общее время. Предложено throttle 0..=1, тяга и массовый расход пропорциональны throttle, ve постоянна; это пока упрощение, не окончательная спецификация. Нужно решить где хранить Engine и команду, как менять команду конкретного корабля, валидировать направление и throttle, обеспечить естественное исчерпание топлива. Не вводить все решения сразу. Пример: A работает 10 с, B 3 с, затем 7 с инерции; оба существуют в одном времени. Старый burn_engine не должен самостоятельно продвигать время реального мира на произвольный длинный манёвр. Пока нет ID, столкновений, гравитации, управления тягой, фиксированного шага или Bevy.

## Дальнейший согласованный план
1. Управление двигателем и естественное исчерпание топлива в общем мире; физический шаг.
2. Подключить Bevy ДО полноценного планировщика: 2D корабли, векторы скорости/тяги, траектории, камера, пауза/ускорение времени, телеметрия. Изучать ECS, компоненты, системы, ресурсы. Физическое ядро оставить независимым от Bevy для headless-тестов и прогнозов.
3. Навигация, перехват, торможение, прогноз и сравнение манёвров.
4. Тактика, задержка света, сенсоры, неопределённость, капитанские команды.
5. Расширенные системы, вооружение, тепло, энергетика, экипаж.

## Отложенные идеи физики (согласовано сохранить)
Разделить Fuel (источник энергии) и Propellant (реактивная масса). PowerSource + PropellantTank + Engine; разные рабочие тела, плотность, объём, молярная масса, условия хранения, совместимость, логистика. F=q*ve, q=rho*Q. При одинаковом массовом расходе и ve плотность сама по себе не меняет тягу, но влияет на объём бака и сухую массу. Тонна жидкого гелия ~8 м³, ртути ~0.074 м³. Для тепловых двигателей характерная скорость ~sqrt(T/M); для ионных важны заряд, масса, энергия ионизации. Идеальная мощность струи P=q*ve²/2=F*ve/2. При ограниченной мощности высокая ve означает меньшую тягу и расход. При 100 МВт: ve=2 км/с, F=100 кН, q=50 кг/с; ve=20 км/с, F=10 кН, q=0.5 кг/с. КПД, теплоотвод, регулируемая скорость истечения, боевой/маршевый режимы — позже. Сейчас не усложнять.

## Возобновление
Не повторять установку Rust, основы Vec или Default. Начать с выбора EngineControl и урока enum. Сохранять наставнический подход, проверять присланный код, не утверждать результаты компиляции без запуска.
