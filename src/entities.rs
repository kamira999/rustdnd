


pub enum EntityType {
    Player,
    NPC,
}

const DEFAULT_ATTRIBUTE_VALUE: i32 = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Attribute {
    Strength,
    Dexterity,
    Constitution,
    Intelligence,
    Wisdom,
    Charisma,
}


#[derive(Debug, Clone, Copy)]
pub struct Attributes {
    pub strength: i32,
    pub dexterity: i32,
    pub constitution: i32,
    pub intelligence: i32,
    pub wisdom: i32,
    pub charisma: i32,
}

impl Default for Attributes {
    fn default() -> Self {
        Self {
            strength: DEFAULT_ATTRIBUTE_VALUE,
            dexterity: DEFAULT_ATTRIBUTE_VALUE,
            constitution: DEFAULT_ATTRIBUTE_VALUE,
            intelligence: DEFAULT_ATTRIBUTE_VALUE,
            wisdom: DEFAULT_ATTRIBUTE_VALUE,
            charisma: DEFAULT_ATTRIBUTE_VALUE,
        }
    }
}

impl Attributes {
    pub fn get_modifier(&self, attr: Attribute) -> i32 {
        match attr{
            Attribute::Strength => (self.strength - 10) / 2,
            Attribute::Dexterity => (self.dexterity - 10) / 2,
            Attribute::Constitution => (self.constitution - 10) / 2,
            Attribute::Intelligence => (self.intelligence - 10) / 2,
            Attribute::Wisdom => (self.wisdom - 10) / 2,
            Attribute::Charisma => (self.charisma - 10) / 2,
        }
    }
}

pub struct Entity {
    pub name: String,
    pub entity_type: EntityType,
}
