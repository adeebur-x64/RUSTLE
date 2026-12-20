use crate::{Command_Context, Error};

/// Replies with Pong!
#[poise::command(slash_command)]
pub async fn ping(ctx: Command_Context<'_>) -> Result<(), Error> {
    ctx.say("Pong!").await?;
    Ok(())
}
