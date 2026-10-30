use std::default;

use crate::entities::{Attributes, Entity};
use crate::items::{Inventory, InventoryItem};

const DEFAULT_ATTRIBUTE_POINTS: i32 = 27;
pub const MINIMUM_ATTRIBUTE_POINTS_IN_CREATOR: i32 = 8;
pub const MAXIMUM_ATTRIBUTE_POINTS_IN_CREATOR: i32 = 15;
pub const MAX_NAME_LENGTH: usize = 35;
pub const DEFAULT_ARMOR_CLASS: i32 = 10;
pub const DEFAULT_HEALTH: i32 = 10;
pub const DOUBLE_ATTRIBUTE_PIVOT: i32 = 14;

#[derive(Debug, Clone)]
pub struct Player
 {
    pub name: String,
    pub attributes: Attributes,
    pub class_data: ClassData,
    pub class_type: ClassType,
    // pub entity: Entity,
    pub experience: i32,
    pub health: i32,
    pub inventory: Inventory,
    pub level: i32,
    base_armor_class: i32,
    pub unallocated_attribute_points: i32,
    pub effects: Vec<Effect>,
}

impl Player {


    pub fn get_armor_class(&self) -> i32 {
        let mut ac = self.base_armor_class;
        for effect in &self.effects {
            if effect.effect_type == EffectType::Buff && effect.target_type == EffectTargetType::ArmorClass {
                match effect.modifier_type {
                    ModifierType::Flat => ac += effect.modifier,
                    ModifierType::Percentage => ac += (ac * effect.modifier) / 100,
                }
            } else if effect.effect_type == EffectType::Debuff && effect.target_type == EffectTargetType::ArmorClass {
                match effect.modifier_type {
                    ModifierType::Flat => ac -= effect.modifier,
                    ModifierType::Percentage => ac -= (ac * effect.modifier) / 100,
                }
            }
        }
        self.base_armor_class
    }
}

impl Default for Player{
    fn default() -> Self {
        Self{ 
            name: "".into(),
            attributes: Attributes::default(),
            class_data: ClassData::default(),
            class_type: ClassType::default(),
            experience: 0,
            health: DEFAULT_HEALTH,
            inventory: Inventory::default(),
            level: 1,
            base_armor_class: DEFAULT_ARMOR_CLASS,
            unallocated_attribute_points: DEFAULT_ATTRIBUTE_POINTS,
            effects: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ClassType {
    #[default]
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

impl ToString for ClassType {
    fn to_string(&self) -> String {
        match self {
            ClassType::Barbarian => "Barbarian".into(),
            ClassType::Bard => "Bard".into(),
            ClassType::Cleric => "Cleric".into(),
            ClassType::Druid => "Druid".into(),
            ClassType::Fighter => "Fighter".into(),
            ClassType::Mage => "Mage".into(),
            ClassType::Monk => "Monk".into(),
            ClassType::MysticGambler => "Mystic Gambler".into(),
            ClassType::Paladin => "Paladin".into(),
            ClassType::Ranger => "Ranger".into(),
            ClassType::Rogue => "Rogue".into(),
            ClassType::Sorcerer => "Sorcerer".into(),
            ClassType::Warden => "Warden".into(),
            ClassType::Warlock => "Warlock".into(),
            ClassType::Wizard => "Wizard".into(),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct ClassData {
    pub class_type: ClassType,
    pub description: String,
    pub passives: Vec<Passive>,
}

#[derive(Debug, Clone, Default)]
pub struct Passive {
    pub name: String,
    pub description: String,
    pub effects: Vec<Effect>,
}

#[derive(Debug, Clone)]
pub struct Effect {
    pub name: String,
    pub description: String,
    pub modifier: i32,
    pub modifier_type: ModifierType,
    pub effect_type: EffectType,
    pub duration: Option<i32>, // Duration in turns, None for permanent effects
    pub target_type: EffectTargetType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectType {
    Buff,
    Debuff,
    Passive
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ModifierType {
    #[default]
    Flat, 
    Percentage
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectTargetType {
    Attack,
    ArmorClass,
    Health,
    TempHealth,
    Initiative,
    
    Strength,
    Dexterity,
    Constitution,
    Intelligence,
    Wisdom,
    Charisma,
}
