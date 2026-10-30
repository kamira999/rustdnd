
const MAX_INVENTORY_SIZE: usize = 20;

#[derive(Debug, Clone)]
pub struct InventoryItem {
    pub name: String,
    pub description: String,
    pub amount: i32,
}

#[derive(Debug, Clone, Default)]
pub struct Inventory {
    pub items: Vec<InventoryItem>,
}

pub enum ArmorClass {
    Light,
    Medium,
    Heavy,
}