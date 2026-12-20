use crate::{Data, Error};
pub mod cat;
pub mod uselessfact;

pub fn all() -> Vec<poise::Command<Data, Error>> {
    vec![uselessfact::uselessfact(), cat::cat()]
}
