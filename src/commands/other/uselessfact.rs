use poise::CreateReply;
use serde::Deserialize;

use crate::{Command_Context, Error};

#[derive(Deserialize)]
struct UselessFact {
    text: String,
}

/// Replies with a random useless fact! Is it useful? Probably not!
#[poise::command(slash_command)]
pub async fn uselessfact(ctx: Command_Context<'_>) -> Result<(), Error> {
    let msg = ctx
        .say("Fetching a random useless fact from the internet!")
        .await?;

    let url = "https://uselessfacts.jsph.pl/random.json?language=en";
    let response = reqwest::get(url).await?;

    if response.status().is_success() {
        let fact: UselessFact = response.json().await?;
        let builder = CreateReply::default().content(format!("**Useless Fact:** {}", fact.text));
        msg.edit(ctx, builder).await?;
    } else {
        let builder = CreateReply::default()
            .content("Oops! I wasn't able to find a useless fact! I'm sorry!");
        msg.edit(ctx, builder).await?;
    }

    Ok(())
}
