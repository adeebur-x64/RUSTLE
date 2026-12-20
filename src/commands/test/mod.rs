use crate::{Data, Error};
pub mod ping;

pub fn all() -> Vec<poise::Command<Data, Error>> {
    vec![ping::ping()]
}
