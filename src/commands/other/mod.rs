use crate::{Data, Error};
pub mod cat;
pub mod cryptoprice;
pub mod dog;
pub mod eightball;
pub mod uselessfact;

pub fn all() -> Vec<poise::Command<Data, Error>> {
    vec![
        uselessfact::uselessfact(),
        cat::cat(),
        dog::dog(),
        cryptoprice::cryptoprice(),
        eightball::eightball(),
    ]
}
