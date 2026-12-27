//! Размеры моделей, от которых зависят расстановка и коллайдеры. Всё в метрах при scale = 1.
use glam::Vec3;

/// Половины сруба (без свеса крыши) и высота конька.
pub const CABIN_SMALL: Vec3 = Vec3::new(2.5, 4.9, 3.0);
pub const CABIN_LARGE: Vec3 = Vec3::new(4.0, 6.8, 5.0);
pub const CHAPEL: Vec3 = Vec3::new(3.0, 12.0, 5.0);
pub const STATION: Vec3 = Vec3::new(3.0, 4.5, 5.0);
/// Верх трубы относительно центра дома (локально).
pub const CHIMNEY_SMALL: Vec3 = Vec3::new(1.1, 6.1, 0.9);
pub const CHIMNEY_LARGE: Vec3 = Vec3::new(1.7, 8.2, 1.5);

/// Опора подъёмника: высота роликов и половина расстояния между кабелями. Кабель идёт вдоль локальной Z.
pub const PYLON_TOP: f32 = 9.0;
pub const PYLON_HALF_GAUGE: f32 = 2.0;
/// Кресло висит, а не стоит: `pos` это низ сиденья, зажим на кабеле ровно над ним на эту высоту.
pub const CHAIR_HANG: f32 = 2.6;
/// Мостик: настил вдоль локальной X, `pos` на уровне снега на берегах, а не на дне жёлоба.
pub const BRIDGE_LEN: f32 = 14.0;
pub const BRIDGE_HALF_WIDTH: f32 = 1.2;
/// Радиус камней A, B, C.
pub const ROCK_RADIUS: [f32; 3] = [1.0, 1.0, 1.0];
pub const LOG_HALF_LEN: f32 = 2.5;
pub const LOG_RADIUS: f32 = 0.24;
pub const POST_RADIUS: f32 = 0.055;

// --- Предметы уровней истории, по готовым моделям. Начало координат на снегу, лицо в −Z, +Z по ходу спуска. ---

/// Ворота: столбы с каменными башмаками на x = ±4.78, фонари внутри пролёта.
pub const GATE_HALF: f32 = 4.78;
pub const GATE_POST: f32 = 0.45;
pub const GATE_LAMP: Vec3 = Vec3::new(3.3, 3.32, 0.0);
/// Цех: сруб 10 × 18 м, конёк 8 м вдоль Z, насквозь проезд 5.2 × 4.15 м. Едут внутри, а не по крыше.
pub const HALL: Vec3 = Vec3::new(5.0, 8.0, 9.0);
pub const HALL_PASS: f32 = 2.6;
pub const HALL_LINTEL: f32 = 4.15;
/// Лампы под затяжками, по краям проезда.
pub const HALL_LAMP: Vec3 = Vec3::new(2.9, 3.80, 6.8);
/// Уклон снега под цехом: дом стоит ровно, поэтому склон под ним выположен в террасу.
pub const HALL_SLOPE: f32 = 0.10;
/// Навес на столбах: x, верх конька, половина конька по z. Под ним штабели, насквозь не проехать.
pub const SHED: Vec3 = Vec3::new(2.75, 4.2, 4.8);
pub const SHED_EAVE: f32 = 2.5;
pub const SHED_LAMP: f32 = 2.4;
/// Навес с заездом на конёк врыт в склон: иначе сугроб перед ним был бы горой.
pub const SHED_SUNK: f32 = 1.0;
/// Штабель: брёвна вдоль X.
pub const STACK: Vec3 = Vec3::new(2.6, 1.03, 1.6);
/// Ледяная глыба при scale = 1: половины габаритов.
pub const ICE: Vec3 = Vec3::new(1.0, 0.72, 0.95);
/// Серак: радиус и высота ледяной башни при scale = 1.
pub const SERAC: Vec3 = Vec3::new(1.5, 5.4, 1.5);
/// Звено грота: длина вдоль Z, полуширина прохода и его высота. Модель скошена под уклон `ARCH_SLOPE`,
/// поэтому звенья стоят на прямом участке ровно с таким уклоном и сходятся без ступеней.
pub const ARCH_LEN: f32 = 12.0;
pub const ARCH_PASS: f32 = 5.6;
pub const ARCH_TOP: f32 = 6.2;
pub const ARCH_SLOPE: f32 = 0.24;
/// Рыбацкая лунка: фонарь на колышке, место огня относительно лунки.
pub const HOLE_LAMP: Vec3 = Vec3::new(0.95, 1.15, 0.30);
/// Костёр контрольной точки: пламя на этой высоте.
pub const BEACON_FIRE: f32 = 1.25;
pub const BEACON_RADIUS: f32 = 0.5;
/// Берлога: груда валунов, половины габаритов и середина груды; лаз в сторону −Z.
pub const DEN: Vec3 = Vec3::new(3.1, 1.15, 2.4);
pub const DEN_BACK: f32 = 0.8;
pub const SNOWGUN_RADIUS: f32 = 0.6;
/// Ратрак и сани: половины корпуса, ход в +Z.
pub const GROOMER: Vec3 = Vec3::new(2.1, 1.45, 3.4);
pub const SLEIGH: Vec3 = Vec3::new(0.8, 0.8, 1.7);
/// Верёвочный мост: начало координат в середине, настил вдоль Z, концы на y = 0, середина провисает.
/// Береговые столбы на x = ±1.1.
pub const ROPE_HALF: f32 = 8.0;
pub const ROPE_SAG: f32 = 0.45;
pub const ROPE_WIDTH: f32 = 1.6;
pub const ROPE_POST: Vec3 = Vec3::new(1.1, 1.42, 8.22);
