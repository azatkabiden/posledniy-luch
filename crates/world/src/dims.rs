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
