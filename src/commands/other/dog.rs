use poise::CreateReply;
use serde::Deserialize;
use serenity::builder::CreateEmbed;
use std::time::Duration;
use tokio::time::sleep;

use crate::{Command_Context, Error};

#[derive(Deserialize)]
struct DogImage {
    url: String,
}

/// Searches the internet to display a dog image!
#[poise::command(slash_command)]
pub async fn dog(ctx: Command_Context<'_>) -> Result<(), Error> {
    let msg = ctx
        .say("Searching the internet for some cute dog images!")
        .await?;

    let url = "https://api.thedogapi.com/v1/images/search";
    let response = reqwest::get(url).await?;

    if response.status().is_success() {
        let images: Vec<DogImage> = response.json().await?;
        let Some(dog) = images.into_iter().next() else {
            let builder = CreateReply::default()
                .content("NOOOO! I wasn't able to search for a dog image! I'm sorry!");
            msg.edit(ctx, builder).await?;
            return Ok(());
        };

        let builder = CreateReply::default()
            .content("Ayy! I was able to find a cute dog image! Here you go!");
        msg.edit(ctx, builder).await?;

        sleep(Duration::from_secs(1)).await;

        msg.delete(ctx).await?;

        let reply = CreateReply::default().embed(CreateEmbed::new().image(dog.url));
        ctx.send(reply).await?;
    } else {
        let builder = CreateReply::default()
            .content("NOOOO! I wasn't able to search for a dog image! I'm sorry!");
        msg.edit(ctx, builder).await?;
    }

    Ok(())
}
