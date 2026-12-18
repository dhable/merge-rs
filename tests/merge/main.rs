mod stub_strategies {
    use std::convert::Infallible;

    pub fn concat_string(lhs: &str, rhs: &str) -> Result<String, Infallible> {
        Ok(lhs.to_owned() + rhs)
    }

    pub fn sum<T: std::ops::Add<Output = T> + Copy>(lhs: &T, rhs: &T) -> Result<T, Infallible> {
        Ok(*lhs + *rhs)
    }

    pub fn max<T: PartialOrd + Copy>(lhs: &T, rhs: &T) -> Result<T, Infallible> {
        if *lhs < *rhs {
            Ok(*rhs)
        } else {
            Ok(*lhs)
        }
    }

    pub fn xor(lhs: &bool, rhs: &bool) -> Result<bool, Infallible> {
        Ok(*lhs != *rhs)
    }
}

// Test Modules
mod basic_enums;
mod basic_structs;
mod generics_enums;
mod generics_structs;
mod nested_enums;
mod unimported;
