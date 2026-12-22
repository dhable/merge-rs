mod stub_strategies {
    use std::convert::Infallible;

    pub fn concat_string(lhs: &mut String, rhs: &str) -> Result<(), Infallible> {
        lhs.push_str(rhs);
        Ok(())
    }

    pub fn sum<T: std::ops::AddAssign + Copy>(lhs: &mut T, rhs: &T) -> Result<(), Infallible> {
        *lhs += *rhs;
        Ok(())
    }

    pub fn max<T: PartialOrd + Copy>(lhs: &mut T, rhs: &T) -> Result<(), Infallible> {
        if *lhs < *rhs {
            *lhs = *rhs;
        }
        Ok(())
    }
}

// Test Modules
mod basic_enums;
mod basic_structs;
mod generics_enums;
mod generics_structs;
mod unimported;
