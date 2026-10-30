
#[derive(Default, Debug, Clone)]
enum DieSides{
    D4,
    D6,
    D8,
    D10,
    D12,
    D16,
    #[default]
    D20, 
    D100,
}

impl TryFrom<i32> for DieSides{
    type Error = &'static str;
    
    fn try_from(n: i32) -> Result<Self, Self::Error>{
        match n {
            4 => Ok(DieSides::D4),
            6 => Ok(DieSides::D6),
            8 => Ok(DieSides::D8),
            10 => Ok(DieSides::D10),
            12 => Ok(DieSides::D12),
            16 => Ok(DieSides::D16),
            20 => Ok(DieSides::D20),
            100 => Ok(DieSides::D100),
            _ => Err("Non-die number")
        }
    }
}



impl Into<i32> for DieSides{
    fn into(self) -> i32{
        match self {
            DieSides::D4 => 4,
            DieSides::D6 => 6,
            DieSides::D8 => 8,
            DieSides::D10 => 10,
            DieSides::D12 => 12,
            DieSides::D16 => 16,
            DieSides::D20 => 20,
            DieSides::D100 => 100,
        }
    }
}

impl DieSides {
    pub fn as_i32(&self) -> i32{
        <DieSides as Into<i32>>::into(self.clone())
    }
}

#[derive(Default, Debug)]
struct Dice{
    pub sides_: DieSides,
}


impl Dice {
    pub fn new(sides: DieSides) -> Self{
        Self{
            sides_: sides,
        }
    }
}

#[derive(Debug, Default)]
pub struct DiceRoll {
    dice_ : Dice,
    count_ : i32,
}

impl DiceRoll{
    pub fn new(count: i32, sides: i32) -> Self{
        Self{
            count_: count,
            dice_: Dice::new(DieSides::try_from(sides).unwrap()),
        }
    }
    
    pub fn roll(&self) -> i32{
        let mut total = 0;
        for _ in 0..self.count_{
            total += rand::random_range(1..=self.dice_.sides_.as_i32());
        }
        return total;
    }
}

impl std::fmt::Display for DiceRoll{
    fn fmt(&self, f: &mut std::fmt::Formatter) -> Result<(), std::fmt::Error>{
        write!(f, "{}d{}", self.count_, self.dice_.sides_.as_i32())
    }
}

