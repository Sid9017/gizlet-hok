//! Skill definitions are shared by the journal, aiming, combat and bots.
use crate::matchplay::Spell;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shape {
    Line,
    Ground,
    SelfCast,
    Dash,
    Friend,
    Enemy,
    Fan,
    Return,
    Swap,
}

#[derive(Clone, Copy)]
pub struct Skill {
    pub spell: Spell,
    pub label: &'static str,
    pub icon: usize,
    pub shape: Shape,
    pub reach: f32,
    pub radius: f32,
    pub cooldown: f32,
    pub power: f32,
}
macro_rules! skill {
    ($spell:expr,$name:literal,$icon:expr,$shape:ident,$reach:literal,$radius:literal,$cd:literal,$power:literal) => {
        Skill {
            spell: $spell,
            label: $name,
            icon: $icon,
            shape: Shape::$shape,
            reach: $reach,
            radius: $radius,
            cooldown: $cd,
            power: $power,
        }
    };
}

// Art order is the order on the three supplemental four-by-three atlases.
// The fourth column of sheet A is reserved for the three camp markers.
macro_rules! arts {
    ($($id:ident $name:literal $icon:literal $shape:ident $range:literal $radius:literal $cd:literal $power:literal),* $(,)?) => {
        #[derive(Clone,Copy,PartialEq,Eq,Debug)]
        pub enum Art { $($id),* }
        impl Art {
            pub const fn skill(self)->Skill{
                match self { $(Self::$id=>skill!(Spell::Art(self),$name,$icon,$shape,$range,$radius,$cd,$power)),* }
            }
        }
    };
}
arts! {
    Drum "护心鼓" 12 SelfCast 0. 46. 6. 0.,
    Rush "踏火步" 13 Dash 136. 38. 4.6 22.,
    Taunt "百鼓齐鸣" 14 SelfCast 0. 113. 11. 14.,
    Cleanse "一瓢清泉" 16 Friend 225. 32. 4.5 0.,
    Wave "回头浪" 17 Line 191. 55. 4. 22.,
    Dome "海月穹" 18 Ground 196. 110. 10. 0.,
    Seed "飞籽" 20 Ground 238. 54. 2.8 18.,
    Vine "牵藤结" 21 Ground 202. 63. 5. 19.,
    Blossom "千枝花信" 22 Ground 215. 102. 9. 36.,
    Seal "方印落" 24 Ground 158. 72. 3.2 29.,
    Wall "叠石垒" 25 Ground 102. 65. 6. 0.,
    Guard "石狮守" 26 Friend 192. 35. 5. 0.,
    Summit "群峰抱谷" 27 Ground 175. 107. 10. 45.,
    Kite "放纸燕" 28 Line 250. 29. 2.7 30.,
    Reel "收金线" 29 Return 435. 35. 2. 32.,
    Glide "借东风" 30 Dash 108. 31. 4.7 0.,
    Flock "长空列阵" 31 Fan 287. 32. 9. 52.,
    Beacon "点灯" 32 Enemy 218. 24. 4.5 15.,
    Chain "跳萤" 33 Enemy 196. 25. 3.6 24.,
    Split "并芯" 34 SelfCast 0. 35. 5. 0.,
    Swarm "百萤夜巡" 35 Ground 211. 94. 9.5 15.,
    Shuttle "穿梭引" 36 Friend 226. 37. 4. 0.,
    Link "同心结" 37 Friend 221. 25. 5. 0.,
    Bridge "铺云桥" 38 Line 223. 48. 5. 0.,
    Cocoon "一梦成茧" 39 Friend 222. 35. 11. 0.,
    Ink "点墨" 40 Fan 106. 42. 2.3 29.,
    Decoy "绘狸" 41 Ground 154. 31. 5. 0.,
    Swap "移形换影" 42 Swap 313. 80. 4. 21.,
    Execute "三笔收锋" 43 Enemy 176. 39. 9. 19.,
    Tail "绯尾扫" 44 Fan 116. 48. 2.7 35.,
    Leap "跃溪" 45 Dash 129. 65. 4.3 26.,
    Reflect "逆鳞" 46 SelfCast 0. 35. 5.6 0.,
    Twins "双鲤逐浪" 47 Enemy 198. 40. 9. 34.,
}
use Art::*;
use Spell::{Blast, Blink, Fire, Helix, Orbit, Return, Ward};
pub const KITS: [[Skill; 4]; 10] = [
    [
        skill!(Return, "回月刃", 0, Line, 232., 36., 2.3, 18.),
        skill!(Orbit, "星潮阵", 1, Ground, 225., 67., 4., 10.),
        skill!(Blink, "掠影", 2, Dash, 109., 26., 3.6, 22.),
        skill!(Helix, "双星螺旋", 3, Line, 347., 41., 8., 23.),
    ],
    [
        skill!(Fire, "烈焰地缝", 4, Line, 265., 29., 5.6, 22.),
        Drum.skill(),
        Rush.skill(),
        Taunt.skill(),
    ],
    [
        skill!(Ward, "潮声疗愈", 5, SelfCast, 0., 68., 5.6, 18.),
        Cleanse.skill(),
        Wave.skill(),
        Dome.skill(),
    ],
    [
        skill!(Blast, "荆棘震荡", 6, Ground, 220., 78., 5.6, 30.),
        Seed.skill(),
        Vine.skill(),
        Blossom.skill(),
    ],
    [Seal.skill(), Wall.skill(), Guard.skill(), Summit.skill()],
    [Kite.skill(), Reel.skill(), Glide.skill(), Flock.skill()],
    [Beacon.skill(), Chain.skill(), Split.skill(), Swarm.skill()],
    [
        Shuttle.skill(),
        Link.skill(),
        Bridge.skill(),
        Cocoon.skill(),
    ],
    [Ink.skill(), Decoy.skill(), Swap.skill(), Execute.skill()],
    [Tail.skill(), Leap.skill(), Reflect.skill(), Twins.skill()],
];

impl Spell {
    pub const fn spec(self) -> Skill {
        match self {
            Return => KITS[0][0],
            Orbit => KITS[0][1],
            Blink => KITS[0][2],
            Helix => KITS[0][3],
            Fire => KITS[1][0],
            Ward => KITS[2][0],
            Blast => KITS[3][0],
            Self::Art(a) => a.skill(),
            Self::Bolt(_) => skill!(self, "普攻", 8, Enemy, 166., 24., 0., 13.),
        }
    }
    pub const fn radius(self) -> f32 {
        self.spec().radius
    }
    pub fn reach(self) -> f32 {
        self.spec().reach
    }
    pub fn lifetime(self) -> f32 {
        match self {
            Return => 1.12,
            Orbit => 2.18,
            Blink => 0.49,
            Helix => 1.73,
            Fire => 1.62,
            Blast => 1.58,
            Ward => 1.48,
            Self::Bolt(_) => 0.31,
            Self::Art(a) => match a {
                Wall | Dome | Bridge => 3.6,
                Taunt => 1.52,
                Swarm => 2.35,
                Execute | Twins => 1.04,
                _ => 0.82,
            },
        }
    }
    pub fn windup(self) -> f32 {
        match self {
            Return => 0.10,
            Orbit => 0.18,
            Blink => 0.,
            Helix => 0.58,
            Fire => 0.64,
            Blast => 0.78,
            Ward => 0.44,
            Self::Bolt(_) => 0.,
            Self::Art(a) => match a {
                Summit | Seal | Blossom | Vine => 0.39,
                Rush | Leap | Glide | Swap | Reflect | Cocoon | Drum | Split | Guard | Decoy => 0.,
                _ => 0.18,
            },
        }
    }
}
