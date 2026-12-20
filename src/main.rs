use serenity::{
    all::{ClientBuilder, Context, EventHandler, GatewayIntents, Ready},
    async_trait,
};

struct Handler;
#[async_trait]
impl EventHandler for Handler {
    async fn ready(&self, ctx: Context, ready: Ready) {
        println!("Logged in as {}", ready.user.name);
    }
}

#[tokio::main]
async fn main() {
    // Bot Setup
    let bot_token = dotenv::var("DISCORD_TOKEN").expect("Please provide a bot token");
    let intents = GatewayIntents::GUILDS
        | GatewayIntents::GUILD_MESSAGES
        | GatewayIntents::MESSAGE_CONTENT
        | GatewayIntents::GUILD_VOICE_STATES;

    let mut client = ClientBuilder::new(&bot_token, intents)
        .event_handler(Handler)
        .await
        .expect("Failed to log into the bot.");

    if let Err(e) = client.start().await {
        println!(
            "An error occurred and the bot has failed to start! \nError: {:?}",
            e
        );
    }
}
