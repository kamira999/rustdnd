use std::default;

use crate::entities::{Attributes, Entity, Attribute};
use crate::items::{Inventory, InventoryItem};
use crate::player::ClassType::Barbarian;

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
    // pub class_data: ClassData,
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
            // class_data: ClassData::default(),
            class_type: ClassType::default_barbarian(),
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

pub const CLASS_TYPES_COUNT: usize = 4;

#[derive(Debug, Clone)]
pub enum ClassType {
    Barbarian(ClassData), 
    // Bard(ClassData),
    // Cleric(ClassData),
    // Druid(ClassData),
    Fighter(ClassData),
    // Mage(ClassData),
    // Monk(ClassData),
    MysticGambler(ClassData),
    // Paladin(ClassData),
    // Ranger(ClassData),
    // Rogue(ClassData),
    // Sorcerer(ClassData),
    Warden(ClassData),
    // Warlock(ClassData),
    // Wizard(ClassData),
}
use ClassType::*;

impl ClassType{
    pub fn default_barbarian() -> Self{
        let data = ClassData::default_barbarian();
        
        Barbarian(data)
    }

    pub fn default_fighter() -> Self{
        let data = ClassData::default_fighter();
    
        Fighter(data)
    }

    
    pub fn default_warden() -> Self{
        let data = ClassData::default_warden();
    
        Warden(data)
    }

    pub fn default_mystic_gambler() -> Self{
        let data = ClassData::default_mystic_gambler();
    
        MysticGambler(data)
    }

    // pub fn default_bard() -> Self{
    //     todo!()
    //     let data = ClassData::default_bard();
        
    //     Bard(data)
    // }

    fn default(self) -> Self{
        match self{
            _ => ClassType::default_barbarian(),
        }
    }
}

impl PartialEq for ClassType{
    fn eq(&self, other: &Self) -> bool {
        if let Barbarian(_) = self && let Barbarian(_) = other {
            return true
        // } else if let Bard(_) = self && let Bard(_) = other{
        //     return true
        // }else if let Cleric(_) = self && let Cleric(_) = other{
        //     return true
        // }else if let Druid(_) = self && let Druid(_) = other{
        //     return true
        }else if let Fighter(_) = self && let Fighter(_) = other{
            return true
        // }else if let Monk(_) = self && let Monk(_) = other{
        //     return true
        }else if let MysticGambler(_) = self && let MysticGambler(_) = other{
            return true
        // }else if let Paladin(_) = self && let Paladin(_) = other{
        //     return true
        // }else if let Ranger(_) = self && let Ranger(_) = other{
        //     return true
        // }else if let Rogue(_) = self && let Rogue(_) = other{
        //     return true
        // }else if let Sorcerer(_) = self && let Sorcerer(_) = other{
        //     return true
        }else if let Warden(_) = self && let Warden(_) = other{
            return true
        // }else if let Warlock(_) = self && let Warlock(_) = other{
        //     return true
        // }else if let Wizard(_) = self && let Wizard(_) = other{
        //     return true
        }
        return false
    }
}

impl ToString for ClassType {
    fn to_string(&self) -> String {
        match self {
            ClassType::Barbarian(_) => "Barbarian".into(),
            // ClassType::Bard(_) => "Bard".into(),
            // ClassType::Cleric(_) => "Cleric".into(),
            // ClassType::Druid(_) => "Druid".into(),
            ClassType::Fighter(_) => "Fighter".into(),
            // ClassType::Monk(_) => "Monk".into(),
            ClassType::MysticGambler(_) => "Mystic Gambler".into(),
            // ClassType::Paladin(_) => "Paladin".into(),
            // ClassType::Ranger(_) => "Ranger".into(),
            // ClassType::Rogue(_) => "Rogue".into(),
            // ClassType::Sorcerer(_) => "Sorcerer".into(),
            ClassType::Warden(_) => "Warden".into(),
            // ClassType::Warlock(_) => "Warlock".into(),
            // ClassType::Wizard(_) => "Wizard".into(),
        }
    }
}

impl Default for ClassType{
    fn default() -> Self {
        todo!()
    }
}

#[derive(Debug, Clone, /*PartialEq*/)]
pub struct ClassData {
    // pub class_type: ClassType,
    pub description: String,
    pub passives: Vec<Passive>,
    pub abilities: Vec<ClassAbility>
}

const BARBARIAN_DESCRIPTION: &str = 
    "For some, their rage springs from a communion with fierce animal spirits. Others draw from a roiling reservoir of anger at a world full of pain. For every barbarian, rage is a power that fuels not just a battle frenzy but also uncanny reflexes, resilience, and feats of strength.";
const WARDEN_DESCRIPTION: &str = 
    "A spiritual protector highly engaged with the mystical and occult. Raised from birth to be a spiritual medium capable of withstanding the possession of great powers and still retaining control over their body. Despite their origins, wardens are protectors of the people. They dedicate their lives to upholding justice and putting down evil– even if it means that they must borrow power from another, they shall put them down too.";

    // const BARBARIAN_PASSIVES: Vec<Passive> = vec![
//     Passive::barbarian_unarmored_defence(),
// ];

impl ClassData{
    fn default_barbarian() -> ClassData {
        // FINISH
        ClassData{
            description: BARBARIAN_DESCRIPTION.to_string(),
            passives: vec![
                Passive::barbarian_unarmored_defence(),
                Passive::extra_attack(),
            ],
            abilities: vec![
                ClassAbility::barbarian_rage(),
            ]
        }
    }

    fn default_fighter() -> ClassData {
        // FINISH
        ClassData{
            description: "Fighters are masters of martial combat, skilled with a variety of weapons and armor. They can adapt to any situation and are capable of taking on multiple foes at once.".to_string(),
            passives: vec![
                Passive::extra_attack(),
                Passive::extra_attack(),
            ],
            abilities: vec![
                // Add fighter abilities here
                ClassAbility::fighter_action_surge(),
            ]
        }
    }

    fn default_warden() -> ClassData {
        // FINISH
        ClassData{
            description: WARDEN_DESCRIPTION.to_string(),
            passives: vec![
                // Add warden passives here
                Passive::extra_attack(), // Placeholder
                Passive::extra_attack(), //Placeholder
            ],
            abilities: vec![
                // Add warden abilities here
                ClassAbility::fighter_action_surge(), // Placeholder
            ]
        }
    }

    fn default_mystic_gambler() -> ClassData {
        // FINISH
        ClassData{
            description: "Mystic Gamblers are masters of chance and fate, using their luck and intuition to manipulate the outcome of events. They are unpredictable and can turn the tide of battle with a well-timed gamble.".to_string(),
            passives: vec![
                Passive::mystic_gambler_lucky_fellow(),
                Passive::mystic_gambler_gamblers_fever(),
            ],
            abilities: vec![
                // Add mystic gambler abilities here
                ClassAbility::mystic_gambler_roll_weapon(),
            ]
        }
    }

    // fn default_bard() -> ClassData {
    //     // FINISH
    //     ClassData{
    //         description: "Bards are versatile spellcasters, capable of both healing and dealing damage. They use their musical talents to inspire allies and manipulate enemies.".to_string(),
    //         passives: vec![
    //             Passive::mystic_gambler_lucky_fellow(),
    //             Passive::mystic_gambler_gamblers_fever(),
    //         ],
    //         abilities: vec![
    //             // Add bard abilities here
    //         ]
    //     }
    // }
}

#[derive(Debug, Clone, Default)]
pub struct Passive {
    pub name: String,
    pub description: String,
    pub effects: Vec<Effect>,
}

const BARBARIAN_UNARMORED_DEFENCE_NAME: &str = "Unarmored Defence";
const BARBARIAN_UNARMORED_DEFENCE_DESCRIPTION: &str = "Your body is as resilient as any armour. While not wearing armour, you add your Constitution Modifier to your Armour Class Armour Class. ";
const MYSTIC_GAMBLER_LUCKY_FELLOW_NAME: &str = "Lucky Fellow";
const MYSTIC_GAMBLER_LUCKY_FELLOW_DESCRIPTION: &str = "Blessed with the luck of the gods, gain a bonus to all saving throws";
const MYSTIC_GAMBLER_LUCKY_FELLOW_BASE_MODIFIER: i32 = 2;
const MYSTIC_GAMBLER_GAMBLERS_FEVER_NAME: &str = "Gambler's Fever";
const MYSTIC_GAMBLER_GAMBLERS_FEVER_DESCRIPTION: &str = "Once you get started, none can stop you. On every successful saving throw, gain a stack. For every stack, add +1 to your next saving throw";
const MYSTIC_GAMBLER_GAMBLERS_FEVER_BASE_MODIFIER: i32 = 1;
const EXTRA_ATTACK_NAME: &str = "Extra Attack";
const EXTRA_ATTACK_DESCRIPTION: &str = "You can make an extra attack every turn";
const EXTRA_ATTACK_MODIFIER: i32 = 1;

impl Passive{
    fn barbarian_unarmored_defence() -> Self{
        Self { 
            name: BARBARIAN_UNARMORED_DEFENCE_NAME.to_string(), 
            description: BARBARIAN_UNARMORED_DEFENCE_DESCRIPTION.to_string(), 
            effects: vec![Effect::barbarian_unarmored_defence()],
        }
    }

    fn mystic_gambler_lucky_fellow() -> Self{
        Self { 
            name: MYSTIC_GAMBLER_LUCKY_FELLOW_NAME.to_string(), 
            description: MYSTIC_GAMBLER_LUCKY_FELLOW_DESCRIPTION.to_string(), 
            effects: vec![Effect::mystic_gambler_lucky_fellow()], 
        }
    }

    fn mystic_gambler_gamblers_fever() -> Self{
        Self { 
            name: MYSTIC_GAMBLER_GAMBLERS_FEVER_NAME.to_string(), 
            description: MYSTIC_GAMBLER_GAMBLERS_FEVER_DESCRIPTION.to_string(), 
            effects: vec![Effect::mystic_gambler_gamblers_fever()] 
        }
    }

    fn extra_attack() -> Self{
        Self { 
            name: EXTRA_ATTACK_NAME.to_string(), 
            description: EXTRA_ATTACK_DESCRIPTION.to_string(), 
            effects: vec![Effect::extra_attack()], 
        }
    }
}

impl PartialEq for Passive {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

#[derive(Debug, Clone)]
pub struct Effect {
    pub name: String,
    pub description: String,
    pub modifier: i32,
    pub modifier_type: ModifierType,
    pub modifier_attribute: Option<Attribute>,
    pub effect_type: EffectType,
    pub duration: Option<i32>, // Duration in turns, None for permanent effects
    pub target_type: EffectTargetType,
    pub stacks: Option<i32>
}

impl Effect{
    fn barbarian_unarmored_defence() -> Self{
        Self { 
            name: BARBARIAN_UNARMORED_DEFENCE_NAME.to_string(), 
            description:  "Your body is as resilient as any armour. While not wearing armour, 
                you add your Constitution Modifier to your Armour Class Armour Class. ".to_string(), 
            modifier: 0, 
            modifier_type: ModifierType::Flat, 
            modifier_attribute: Some(Attribute::Constitution),
            effect_type: EffectType::Passive, 
            duration: None, 
            target_type: EffectTargetType::ArmorClass,
            stacks: None,
            // ..default::Default(),
        }
    }

    fn barbarian_rage() -> Self{
        Self { 
            name: BARBARIAN_RAGE_NAME.to_string(), 
            description: BARBARIAN_RAGE_DESCRIPTION.to_string(), 
            modifier: BARBARIAN_RAGE_DAMAGE_BONUS, 
            modifier_type: ModifierType::Flat, 
            modifier_attribute: None, 
            effect_type: EffectType::Buff, 
            duration: Some(BARBARIAN_RAGE_DURATION), 
            target_type: EffectTargetType::Damage,
            stacks: None
        }
    }

    fn mystic_gambler_lucky_fellow() -> Self{
        Self { 
            name: MYSTIC_GAMBLER_LUCKY_FELLOW_NAME.to_string(), 
            description: MYSTIC_GAMBLER_LUCKY_FELLOW_NAME.to_string(), 
            modifier: MYSTIC_GAMBLER_LUCKY_FELLOW_BASE_MODIFIER, 
            modifier_type: ModifierType::Flat, 
            modifier_attribute: None, 
            effect_type: EffectType::Passive, 
            duration: None, 
            target_type: EffectTargetType::SavingThrows,
            stacks: None
        }
    }

    fn mystic_gambler_gamblers_fever() -> Self{
        Self{
            name: MYSTIC_GAMBLER_GAMBLERS_FEVER_NAME.to_string(), 
            description: MYSTIC_GAMBLER_GAMBLERS_FEVER_DESCRIPTION.to_string(), 
            modifier: MYSTIC_GAMBLER_GAMBLERS_FEVER_BASE_MODIFIER, 
            modifier_type: ModifierType::Flat, 
            modifier_attribute: None, 
            effect_type: EffectType::Passive, 
            duration: None, 
            target_type: EffectTargetType::SavingThrows,
            stacks: Some(0)
        }
    }

    fn mystic_gambler_roll_weapon() -> Self{
        Self{
            name: MYSTIC_GAMBLER_ROLL_WEAPON_NAME.to_string(), 
            description: MYSTIC_GAMBLER_ROLL_WEAPON_DESCRIPTION.to_string(), 
            modifier: 0, 
            modifier_type: ModifierType::Flat, 
            modifier_attribute: None, 
            effect_type: EffectType::Buff, 
            duration: None, 
            target_type: EffectTargetType::GiveWeapon,
            stacks: None
        }
    }

    fn fighter_action_surge() -> Self{
        Self{
            name: FIGHTER_ACTION_SURGE_NAME.to_string(), 
            description: FIGHTER_ACTION_SURGE_DESCRIPTION.to_string(), 
            modifier: FIGHTER_ACTION_SURGE_MODIFIER, //
            modifier_type: ModifierType::Flat, 
            modifier_attribute: None, 
            effect_type: EffectType::Buff, 
            duration: Some(FIGHTER_ACTION_SURGE_DURATION), // Duration in turns
            target_type: EffectTargetType::Actions,
            stacks: None
        }
    }

    fn extra_attack() -> Self{
        Self{
            name: EXTRA_ATTACK_NAME.to_string(), 
            description: EXTRA_ATTACK_DESCRIPTION.to_string(), 
            modifier: EXTRA_ATTACK_MODIFIER, 
            modifier_type: ModifierType::Flat, 
            modifier_attribute: None, 
            effect_type: EffectType::Passive, 
            duration: None, 
            target_type: EffectTargetType::Attacks,
            stacks: None
        }
    }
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
    Damage,
    ArmorClass,
    Health,
    TempHealth,
    Initiative,
    SavingThrows,
    Attacks,
    GiveWeapon,
    Actions,

    Strength,
    Dexterity,
    Constitution,
    Intelligence,
    Wisdom,
    Charisma,
}

#[derive(Debug, Clone)]
pub struct ClassAbility{
    pub name: String,
    pub description: String,
    pub effect: Effect,
    //impl rest
}

const BARBARIAN_RAGE_NAME: &str = "Rage";
const BARBARIAN_RAGE_DESCRIPTION: &str = "In battle, you fight with primal ferocity. On your turn, you can enter a rage as a bonus action. While raging, you gain the following benefits if you aren't wearing heavy armor: You have advantage on Strength checks and Strength saving throws. When you make a melee weapon attack using Strength, you gain a bonus to the damage roll that increases as you gain levels as a barbarian, as shown in the Rage Damage column of the Barbarian table. You have resistance to bludgeoning, piercing, and slashing damage. If you are able to cast spells, you can't cast them or concentrate on them while raging.";
const BARBARIAN_RAGE_DAMAGE_BONUS: i32 = 2;
const BARBARIAN_RAGE_DURATION: i32 = 5; // Duration in turns
const MYSTIC_GAMBLER_ROLL_WEAPON_NAME: &str = "Roll Weapon";
const MYSTIC_GAMBLER_ROLL_WEAPON_DESCRIPTION: &str = "On Character creation, choose a list of 6 simple or martial weapons. On spell cast, roll a 1d6 to conjure randomly one of the chosen weapons";
const FIGHTER_ACTION_SURGE_NAME: &str = "Action Surge";
const FIGHTER_ACTION_SURGE_DESCRIPTION: &str = "You can push yourself beyond your normal limits for a moment. On your turn, you can take one additional action.";
const FIGHTER_ACTION_SURGE_MODIFIER: i32 = 1;
const FIGHTER_ACTION_SURGE_DURATION: i32 = 1; // Duration in turns

impl ClassAbility{
    fn barbarian_rage() -> Self{

        Self { 
            name: BARBARIAN_RAGE_NAME.to_string(), 
            description: BARBARIAN_RAGE_DESCRIPTION.to_string(), 
            effect: Effect::barbarian_rage(), 
        }
    }
    
    fn mystic_gambler_roll_weapon() -> Self{
        Self {
            name: MYSTIC_GAMBLER_ROLL_WEAPON_NAME.to_string(), 
            description: MYSTIC_GAMBLER_ROLL_WEAPON_DESCRIPTION.to_string(), 
            effect: Effect::mystic_gambler_roll_weapon(), 
        }
    }

    fn fighter_action_surge() -> Self{
        Self {
            name: FIGHTER_ACTION_SURGE_NAME.to_string(),
            description: FIGHTER_ACTION_SURGE_DESCRIPTION.to_string(),
            effect: Effect::fighter_action_surge(),
        }
    }
}