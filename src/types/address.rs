use crate::Chain;


// Address type
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Address {
    pub chain: Chain,
    pub value: String
}

impl Address {
    pub fn new<V>(chain: Chain, value: V) -> Self
    where 
        V: Into<String>
    {
        Self { 
            chain, 
            value: value.into() 
        }
    }

    pub fn as_str(&self) -> &str {
        &self.value
    }
}