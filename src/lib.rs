mod command;
pub mod config;

use crate::{
    command::{age, avatar, dice, isthistrue, stealth},
    config::Config,
};

use std::{collections::HashMap, sync::Arc};

use log::error;
use poise::{
    CreateReply, FrameworkError, ReplyHandle,
    serenity_prelude::{self as serenity, CreateAllowedMentions, UserId},
};
use tokio::sync::RwLock;

const EMOJI_SETH: &str = "<a:seth:1525528736269861004>";
const EMOJI_SETH_GLASSES: &str = "<a:seth_glasses:1525529313154433175>";
const EMOJI_SETH_NO: &str = "<a:seth_no:1525529208565268652>";
const EMOJI_SETH_COLLAPSED: &str = "<:seth_collapsed:1525528808579534938>";
const EMOJI_SETH_EXHAUSTED: &str = "<a:seth_exhausted:1525528651498651708>";
const EMOJI_SETH_DRAWING: &str = "<a:seth_drawing:1525607969889321181>";
const EMOJI_SETH_DIZZY: &str = "<a:seth_dizzy:1525607874779156521>";
const EMOJI_SETH_PANIC: &str = "<:seth_panic:1525607783049990174>";
const EMOJI_SETH_SURPRISED: &str = "<:seth_surprised:1525608068476567693>";

pub type Data = Arc<RwLock<AppData>>;
pub type BoxedError = anyhow::Error; //Box<dyn std::error::Error + Send + Sync>;
pub type Context<'a> = poise::Context<'a, Data, BoxedError>;

pub struct Bot {
    token: String,
    data: Data,
}

impl Bot {
    pub fn new(token: String, config: Config) -> Self {
        Self {
            token,
            data: Arc::new(RwLock::new(AppData::init(config))),
        }
    }

    pub async fn start(self) {
        let framework = poise::Framework::builder()
            .options(poise::FrameworkOptions {
                initialize_owners: true,
                on_error: |err| Box::pin(handle_error(err)),
                commands: vec![age(), isthistrue(), avatar(), dice(), stealth()],
                ..Default::default()
            })
            .setup(|ctx, _ready, framework| {
                Box::pin(async move {
                    poise::builtins::register_globally(ctx, &framework.options().commands).await?;
                    Ok(self.data)
                })
            })
            .build();

        let client =
            serenity::ClientBuilder::new(self.token, serenity::GatewayIntents::non_privileged())
                .framework(framework)
                .await;

        client.unwrap().start().await.unwrap();
    }
}

async fn handle_error(err: FrameworkError<'_, Data, anyhow::Error>) {
    error!("{}", err);
}

async fn get_ephemeral_preference(ctx: Context<'_>) -> bool {
    ctx.data()
        .read()
        .await
        .users
        .get(&ctx.author().id)
        .map(|user| user.stealth)
        .unwrap_or(false)
}

async fn simple_send(
    ctx: Context<'_>,
    always_ephemeral: bool,
    forbid_mentions: bool,
    content: String,
) -> Result<ReplyHandle<'_>, BoxedError> {
    let ephemeral = if always_ephemeral {
        true
    } else {
        get_ephemeral_preference(ctx).await
    };

    let mut reply = CreateReply::default().ephemeral(ephemeral).content(content);

    if forbid_mentions {
        reply = reply.allowed_mentions(CreateAllowedMentions::default().empty_users());
    }

    Ok(ctx.send(reply).await?)
}

async fn simple_edit<'a>(
    ctx: Context<'_>,
    handle: &ReplyHandle<'a>,
    always_ephemeral: bool,
    content: String,
) -> Result<(), BoxedError> {
    let ephemeral = if always_ephemeral {
        true
    } else {
        get_ephemeral_preference(ctx).await
    };

    let reply = CreateReply::default().ephemeral(ephemeral).content(content);

    Ok(handle.edit(ctx, reply).await?)
}

impl Default for UserPrefs {
    fn default() -> Self {
        Self { stealth: false }
    }
}

#[derive(Default, Debug)]
pub struct AppData {
    users: HashMap<UserId, UserPrefs>,
    config: Config,
}

impl AppData {
    pub fn init(config: Config) -> Self {
        Self {
            config,
            users: HashMap::new(),
        }
    }
}

#[derive(Debug)]
pub struct UserPrefs {
    stealth: bool,
}

impl UserPrefs {
    /// Changes stealth flag to new stealth if Some is provided, or flips it if None is provided.
    pub fn toggle_stealth(&mut self, new_stealth: Option<bool>) {
        if let Some(stealth) = new_stealth {
            self.stealth = stealth;
        } else {
            self.stealth = !self.stealth;
        }
    }
}
