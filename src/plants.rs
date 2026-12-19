pub const MAX_PLANT_ID: u8 = 52;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlantDef {
    pub id: u8,
    pub name: &'static str,
    pub prerequisite_id: Option<u8>,
    pub prerequisite_note: Option<&'static str>,
    pub experimental: bool,
    pub warning: Option<&'static str>,
}

const fn base(id: u8, name: &'static str) -> PlantDef {
    PlantDef {
        id,
        name,
        prerequisite_id: None,
        prerequisite_note: None,
        experimental: false,
        warning: None,
    }
}

const fn upgrade(
    id: u8,
    name: &'static str,
    prerequisite_id: u8,
    prerequisite_note: &'static str,
) -> PlantDef {
    PlantDef {
        id,
        name,
        prerequisite_id: Some(prerequisite_id),
        prerequisite_note: Some(prerequisite_note),
        experimental: false,
        warning: None,
    }
}

pub const PLANTS: &[PlantDef] = &[
    base(0, "Peashooter"),
    PlantDef {
        id: 1,
        name: "Sunflower",
        prerequisite_id: None,
        prerequisite_note: None,
        experimental: false,
        warning: Some("Transforming an existing plant into Sunflower can crash; seed slider avoids this."),
    },
    base(2, "Cherry Bomb"),
    base(3, "Wall-nut"),
    base(4, "Potato Mine"),
    base(5, "Snow Pea"),
    base(6, "Chomper"),
    base(7, "Repeater"),
    base(8, "Puff-shroom"),
    base(9, "Sun-shroom"),
    base(10, "Fume-shroom"),
    base(11, "Grave Buster"),
    base(12, "Hypno-shroom"),
    base(13, "Scaredy-shroom"),
    base(14, "Ice-shroom"),
    base(15, "Doom-shroom"),
    base(16, "Lily Pad"),
    base(17, "Squash"),
    base(18, "Threepeater"),
    base(19, "Tangle Kelp"),
    base(20, "Jalapeno"),
    base(21, "Spikeweed"),
    base(22, "Torchwood"),
    base(23, "Tall-nut"),
    base(24, "Sea-shroom"),
    base(25, "Plantern"),
    base(26, "Cactus"),
    base(27, "Blover"),
    base(28, "Split Pea"),
    base(29, "Starfruit"),
    base(30, "Pumpkin"),
    base(31, "Magnet-shroom"),
    base(32, "Cabbage-pult"),
    PlantDef {
        id: 33,
        name: "Flower Pot",
        prerequisite_id: None,
        prerequisite_note: Some("Roof platform plant"),
        experimental: false,
        warning: None,
    },
    base(34, "Kernel-pult"),
    base(35, "Coffee Bean"),
    base(36, "Garlic"),
    base(37, "Umbrella Leaf"),
    PlantDef {
        id: 38,
        name: "Marigold",
        prerequisite_id: None,
        prerequisite_note: None,
        experimental: false,
        warning: Some("Transforming an existing plant into Marigold can crash; seed slider avoids this."),
    },
    base(39, "Melon-pult"),
    upgrade(40, "Gatling Pea", 7, "Requires Repeater (ID 7)"),
    upgrade(41, "Twin Sunflower", 1, "Requires Sunflower (ID 1)"),
    upgrade(42, "Gloom-shroom", 10, "Requires Fume-shroom (ID 10)"),
    upgrade(43, "Cattail", 16, "Requires Lily Pad (ID 16)"),
    upgrade(44, "Winter Melon", 39, "Requires Melon-pult (ID 39)"),
    upgrade(45, "Gold Magnet", 31, "Requires Magnet-shroom (ID 31)"),
    upgrade(46, "Spikerock", 21, "Requires Spikeweed (ID 21)"),
    upgrade(47, "Cob Cannon", 34, "Requires two adjacent Kernel-pults (ID 34)"),
    PlantDef {
        id: 48,
        name: "Imitater",
        prerequisite_id: None,
        prerequisite_note: None,
        experimental: true,
        warning: Some("Experimental: disabled (no memory written) because writing type ID 48 alone crashes when planted. Stays disabled until runtime planting test passes."),
    },
    PlantDef {
        id: 49,
        name: "Explode-o-nut",
        prerequisite_id: None,
        prerequisite_note: None,
        experimental: false,
        warning: Some("Mini-game variant. Runtime behavior in normal levels unverified."),
    },
    PlantDef {
        id: 50,
        name: "Giant Wall-nut",
        prerequisite_id: None,
        prerequisite_note: None,
        experimental: false,
        warning: Some("May crash in some mini-games. Runtime behavior unverified."),
    },
    PlantDef {
        id: 51,
        name: "Sprout",
        prerequisite_id: None,
        prerequisite_note: None,
        experimental: false,
        warning: Some("Zen Garden plant. Runtime behavior in normal levels unverified."),
    },
    PlantDef {
        id: 52,
        name: "Backwards Repeater",
        prerequisite_id: None,
        prerequisite_note: None,
        experimental: false,
        warning: Some("Left-facing Repeater. Runtime behavior in normal levels unverified."),
    },
];

pub fn get_plant(id: u8) -> Option<&'static PlantDef> {
    if id > MAX_PLANT_ID {
        return None;
    }
    PLANTS.get(id as usize)
}
