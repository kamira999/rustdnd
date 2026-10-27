
const MAX_INVENTORY_SIZE: usize = 20;

pub struct Item {
    pub name: String,
    pub description: String,
    pub amount: i32,
}

impl ItemTrait for Item {
    fn name(&self) -> &String {
        &self.name
    }

    fn description(&self) -> &String {
        &self.description
    }

    fn amount(&self) -> i32 {
        self.amount
    }
}

pub struct Weapon {
    pub name: String,
    pub description: String,
    pub damage: i32,
}

impl ItemTrait for Weapon {
    fn name(&self) -> &String {
        &self.name
    }

    fn description(&self) -> &String {
        &self.description
    }

    fn amount(&self) -> i32 {
        1
    }
}

pub trait ItemTrait{
    fn name(&self) -> &String;
    fn description(&self) -> &String;
    fn amount(&self) -> i32;
}

pub struct Inventory<T: ItemTrait> {
    pub items: Vec<T>,
}

pub enum ArmorClass {
    Light,
    Medium,
    Heavy,
}