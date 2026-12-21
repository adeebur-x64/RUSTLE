use poise::CreateReply;
use serde::Deserialize;
use std::collections::HashMap;

use crate::{Command_Context, Error};

#[derive(Deserialize)]
struct CryptoPrice {
    usd: f64,
}

/// Replies with the current price of the specified crypto currrency!
#[poise::command(slash_command)]
pub async fn cryptoprice(
    ctx: Command_Context<'_>,
    #[description = "Name of crypto whose price you want to know. Ex. Bitcoin, Ethereum, Dogecoin"]
    coin: String,
) -> Result<(), Error> {
    let coin_id = coin.to_lowercase();

    let msg = ctx
        .say(format!("Fetching the current price of **{}**", coin))
        .await?;

    let url = format!(
        "https://api.coingecko.com/api/v3/simple/price?ids={}&vs_currencies=usd",
        coin_id
    );

    let client = reqwest::Client::new();
    let response = client
        .get(&url)
        .header(reqwest::header::USER_AGENT, "RUSTLE_DISCORD_BOT")
        .send()
        .await?;

    if response.status().is_success() {
        let prices: HashMap<String, CryptoPrice> = response.json().await?;

        if let Some(price) = prices.get(&coin_id) {
            let builder = CreateReply::default().content(format!(
                "The current price of **{}** is **${}**",
                coin, price.usd
            ));
            msg.edit(ctx, builder).await?;
        } else {
            let builder = CreateReply::default()
            .content("I encountered an error while fetching the price. Maybe the input isn't a cryptocurrency?");
            msg.edit(ctx, builder).await?;
        }
    } else {
        let builder = CreateReply::default()
            .content("I encountered an error while fetching the price. Maybe the input isn't a cryptocurrency?");
        msg.edit(ctx, builder).await?;
    }

    Ok(())
}
