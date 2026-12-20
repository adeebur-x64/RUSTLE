use crate::{Data, Error};

pub mod other;
pub mod test;

pub fn all() -> Vec<poise::Command<Data, Error>> {
    let mut commands = Vec::new();
    commands.extend(other::all());
    commands.extend(test::all());
    commands
}
