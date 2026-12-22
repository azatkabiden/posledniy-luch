//! Описание мира: его строит `world`, читают `sim`, `gfx`, `fx`, `audio`.
use crate::grid::Grid;
use glam::{Vec2, Vec3};

/// Высота фонарного стекла над снегом и прочие размеры, общие для моделей и расстановки.
pub const LAMP_GLASS_HEIGHT: f32 = 2.75;
/// Смещение столба от стекла фонаря по локальной оси +X модели.
pub const LAMP_POLE_OFFSET: f32 = 0.42;
/// Точка крепления гирлянды относительно центра стекла (локально).
pub const GARLAND_ANCHOR: Vec3 = Vec3::new(LAMP_POLE_OFFSET, 0.40, 0.0);

#[derive(Clone, Copy, Debug)]
pub struct TreeInstance {
    /// Основание ствола на поверхности.
    pub pos: Vec3,
    pub yaw: f32,
    /// Высота дерева в метрах (модель нормирована на высоту 1).
    pub height: f32,
    /// Какой из `TREE_VARIANTS` вариантов.
    pub variant: u8,
    /// 0..1, множитель снеговой нагрузки (0 голая хвоя, 1 завалено).
    pub snow: f32,
    /// Запечённый свет ламп: направление на источник и освещённость (линейно, до умножения на lamp_on).
    pub lamp_dir: Vec3,
    pub lamp: f32,
}
pub const TREE_VARIANTS: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum PropKind {
    CabinSmall, CabinLarge, Chapel,
    LampPost, LiftPylon, LiftChair, LiftStation,
    RockA, RockB, RockC, FallenLog, Stump,
    FencePost, TrailSign, Bench, WoodPile, FirePit, SkiRack, Snowman, Barrel, Bridge,
}
#[derive(Clone, Copy, Debug)]
pub struct PropInstance {
    pub kind: PropKind,
    /// Начало координат модели стоит на снегу; у LampPost это проекция центра стекла на снег.
    pub pos: Vec3,
    pub yaw: f32,
    pub scale: f32,
    pub lamp_dir: Vec3,
    pub lamp: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct Lamp {
    pub pos: Vec3,
    /// Линейный цвет, максимум компоненты = 1.
    pub color: Vec3,
    /// Освещённость на расстоянии 1 м.
    pub intensity: f32,
    /// Значение tod, при котором лампа загорается (зажигаются по очереди).
    pub on_at: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct Garland {
    pub a: Vec3,
    pub b: Vec3,
    pub sag: f32,
    pub bulbs: u16,
}
#[derive(Clone, Copy, Debug)]
pub struct Cable {
    pub a: Vec3,
    pub b: Vec3,
    pub sag: f32,
    pub radius: f32,
}

#[derive(Clone, Copy, Debug)]
pub enum Collider {
    /// Вертикальный цилиндр от `base` вверх.
    Cylinder { base: Vec3, radius: f32, height: f32 },
    /// Коробка, повёрнутая вокруг Y.
    Box { center: Vec3, half: Vec3, yaw: f32 },
    Sphere { center: Vec3, radius: f32 },
}

/// Свойства снега в точке. Хранится сеткой с шагом `near`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct Surface {
    /// 0 целина .. 255 укатанный вельвет.
    pub groomed: u8,
    /// Глубина рыхлого снега, 255 = 1 м.
    pub powder: u8,
    /// Открытая скала.
    pub rock: u8,
    /// Видимость неба (AO), 255 = открыто.
    pub sky: u8,
}

/// Место, о котором интерфейс и музыка могут рассказать.
#[derive(Clone, Debug)]
pub struct Landmark {
    pub pos: Vec3,
    pub radius: f32,
    /// Название по-русски, например «Тихая просека».
    pub name: &'static str,
}

/// Весь мир. Поля-сетки в координатах (x, z).
pub struct World {
    /// Играбельная гора, шаг ~1 м. Поверхность = `near.bspline`.
    pub near: Grid<f32>,
    pub surface: Grid<Surface>,
    /// Дальние горы и долина, шаг ~16 м, накрывает и `near` (там опущена на пару метров ниже).
    pub far: Grid<f32>,
    /// tan угла места, выше которого солнце видно из точки (азимут солнца фиксирован, см. atmosphere::SUN_AZIMUTH).
    /// Учитывает рельеф near+far и крупные группы деревьев. Шаг ~2 м на `near`.
    pub sun_horizon: Grid<f32>,
    /// То же для `far`.
    pub far_sun_horizon: Grid<f32>,
    /// Освещённость снега лампами (все включены), шаг 0.5 м, только вокруг деревни; тени домов и столбов учтены.
    pub lamp_map: Grid<f32>,
    pub trees: Vec<TreeInstance>,
    pub props: Vec<PropInstance>,
    pub lamps: Vec<Lamp>,
    pub garlands: Vec<Garland>,
    pub cables: Vec<Cable>,
    /// Верх дымовых труб.
    pub smoke: Vec<Vec3>,
    pub colliders: Vec<Collider>,
    /// Осевая линия основного маршрута, шаг ~8 м, сверху вниз.
    pub route: Vec<Vec3>,
    pub landmarks: Vec<Landmark>,
    pub spawn: Vec3,
    /// Направление старта (рыскание вокруг Y, 0 = +Z).
    pub spawn_yaw: f32,
    /// Финиш: площадь деревни.
    pub finish: Vec3,
}

impl World {
    pub fn height(&self, x: f32, z: f32) -> f32 {
        self.near.bspline(Vec2::new(x, z)).0
    }
    pub fn normal(&self, x: f32, z: f32) -> Vec3 {
        self.near.normal(Vec2::new(x, z))
    }
    pub fn surface_at(&self, x: f32, z: f32) -> Surface {
        let q = (Vec2::new(x, z) - self.surface.origin) / self.surface.cell;
        self.surface.at(q.x.round() as i32, q.y.round() as i32)
    }
    /// Доля пройденного маршрута 0..1 по ближайшей точке оси.
    pub fn progress(&self, p: Vec3) -> f32 {
        if self.route.len() < 2 {
            return 0.0;
        }
        let (mut best, mut at) = (f32::MAX, 0.0);
        for (i, w) in self.route.windows(2).enumerate() {
            let (a, d) = (Vec2::new(w[0].x, w[0].z), Vec2::new(w[1].x - w[0].x, w[1].z - w[0].z));
            let q = Vec2::new(p.x, p.z) - a;
            let t = (q.dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0);
            let e = (q - d * t).length_squared();
            if e < best {
                (best, at) = (e, i as f32 + t);
            }
        }
        at / (self.route.len() - 1) as f32
    }
}
