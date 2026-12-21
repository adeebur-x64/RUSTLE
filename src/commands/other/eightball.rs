use crate::{Command_Context, Error};
use rand::seq::IndexedRandom;

/// Replies with a random prediction of the question you ask!
#[poise::command(slash_command)]
pub async fn eightball(
    ctx: Command_Context<'_>,
    #[description = "Enter your question here. Doesn't need to end with a '?'"] question: String,
) -> Result<(), Error> {
    let answers = [
        "Yep Definitely!",
        "Not at all!",
        "Nope",
        "Yep",
        "What kind of question is this? Obviously no!",
        "Never!",
        "I'm not sure about this one.",
        "Yeah!",
        "Maybe!",
        "There is a high chance of that happening!",
        "No.",
        "Very unlikely.",
        "I'm doubtful that's gonna happen",
        "Without a doubt!",
        "Absolutely!",
    ];

    let bot_prediction = answers.choose(&mut rand::rng()).unwrap();

    let msg = ctx.say(format!("**{}**", bot_prediction)).await?;

    Ok(())
}
