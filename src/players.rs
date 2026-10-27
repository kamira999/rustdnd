use crate::entities::{Attributes, Entity};
use crate::items::{Inventory, ItemTrait};

pub struct Player<T: ItemTrait> {
    pub attributes: Attributes,
    pub class_data: ClassData,
    pub class_type: ClassType,
    pub entity: Entity,
    pub experience: i32,
    pub health: i32,
    pub inventory: Inventory<T>,
    pub level: i32,
}

pub enum ClassType {
    Barbarian,
    Bard,
    Cleric,
    Druid,
    Fighter,
    Mage,
    Monk,
    MysticGambler,
    Paladin,
    Ranger,
    Rogue,
    Sorcerer,
    Warden,
    Warlock,
    Wizard,
}

pub struct ClassData {
    pub class_type: ClassType,
    pub description: String,
    pub passives: Vec<Passive>,
}

pub struct Passive {
    pub name: String,
    pub description: String,
    pub effects: Vec<Effect>,
}

pub struct Effect {
    pub name: String,
    pub description: String,
}
