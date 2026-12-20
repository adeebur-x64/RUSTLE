use poise::CreateReply;
use serde::Deserialize;
use serenity::builder::CreateEmbed;
use std::time::Duration;
use tokio::time::sleep;

use crate::{Command_Context, Error};

#[derive(Deserialize)]
struct CatImage {
    url: String,
}

/// Searches the internet to display a cat image!
#[poise::command(slash_command)]
pub async fn cat(ctx: Command_Context<'_>) -> Result<(), Error> {
    let msg = ctx
        .say("Searching the internet for some cute cat images!")
        .await?;

    let url = "https://api.thecatapi.com/v1/images/search";
    let response = reqwest::get(url).await?;

    if response.status().is_success() {
        let images: Vec<CatImage> = response.json().await?;
        let Some(cat) = images.into_iter().next() else {
            let builder = CreateReply::default()
                .content("NOOOO! I wasn't able to search for a cat image! I'm sorry!");
            msg.edit(ctx, builder).await?;
            return Ok(());
        };

        let builder = CreateReply::default()
            .content("Ayy! I was able to find a cute cat image! Here you go!");
        msg.edit(ctx, builder).await?;

        sleep(Duration::from_secs(1)).await;

        msg.delete(ctx).await?;

        let reply = CreateReply::default().embed(CreateEmbed::new().image(cat.url));
        ctx.send(reply).await?;
    } else {
        let builder = CreateReply::default()
            .content("NOOOO! I wasn't able to search for a cat image! I'm sorry!");
        msg.edit(ctx, builder).await?;
    }

    Ok(())
}
