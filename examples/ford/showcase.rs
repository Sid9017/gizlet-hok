//! Journal order is independent of the match size. The original four slots
//! must stay in combat order because the 2v2 simulation indexes those actors.
pub struct Hero {
    pub asset: &'static str,
    pub name: &'static str,
    pub title: &'static str,
    pub role: &'static str,
    pub prop: &'static str,
    pub action: &'static str,
    pub radius: f32,
    pub tint: [u8; 3],
}

impl Hero {
    pub fn scale(&self) -> f32 {
        (180. * 2.96 / (480. * self.radius)).min(1.)
    }
}

// Radius includes equipment and animation. Checked against the actual GLBs by --review.
#[rustfmt::skip]
pub const HEROES: [Hero; 10] = [
    Hero { asset: "lilac", name: "星弦", title: "织星术士", role: "法师", prop: "月杖", action: "回月刃", radius: 1.08, tint: [182, 139, 255] },
    Hero { asset: "ember", name: "烬锋", title: "赤焰先锋", role: "坦克", prop: "战鼓", action: "烈焰地缝", radius: 1.21, tint: [255, 115, 65] },
    Hero { asset: "tide", name: "朔风", title: "潮汐守卫", role: "辅助", prop: "瓷壶", action: "潮声疗愈", radius: 1.18, tint: [97, 221, 255] },
    Hero { asset: "fern", name: "青羽", title: "森语使者", role: "法师", prop: "叶扇", action: "荆棘震荡", radius: 1.14, tint: [161, 238, 80] },
    Hero { asset: "slate", name: "砚山", title: "镇山石匠", role: "坦克", prop: "石砚", action: "叠石垒", radius: 1.4, tint: [102, 249, 209] },
    Hero { asset: "swift", name: "晴鸢", title: "逐风信使", role: "射手", prop: "纸燕", action: "收金线", radius: 1.45, tint: [255, 183, 49] },
    Hero { asset: "wick", name: "流萤", title: "提灯守夜人", role: "射手", prop: "琉璃灯", action: "百萤夜巡", radius: 1.02, tint: [255, 219, 90] },
    Hero { asset: "silk", name: "云绡", title: "织霞引路人", role: "辅助", prop: "金梭", action: "同心结", radius: 0.91, tint: [255, 126, 177] },
    Hero { asset: "ink", name: "墨狸", title: "点墨行者", role: "刺客", prop: "墨笔", action: "移形换影", radius: 1.35, tint: [161, 139, 251] },
    Hero { asset: "koi", name: "绯鲤", title: "溯溪舞者", role: "刺客", prop: "锦鲤坠", action: "跃溪", radius: 1.23, tint: [255, 118, 83] },
];
