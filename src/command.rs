use std::{
    ops::{Add, Div, Mul},
    time::SystemTime,
};

use chrono::{DateTime, Utc};
use log::info;
use owo_colors::OwoColorize;
use poise::{
    CreateReply,
    serenity_prelude::{self as serenity, CreateAllowedMentions, Message, User},
};

use crate::{
    BoxedError, Context, Data, EMOJI_SETH, EMOJI_SETH_DIZZY, EMOJI_SETH_DRAWING,
    EMOJI_SETH_EXHAUSTED, EMOJI_SETH_GLASSES, EMOJI_SETH_NO, EMOJI_SETH_PANIC,
    EMOJI_SETH_SURPRISED, UserPrefs, simple_edit, simple_send,
};

/// Toggles user's stealth mode
#[poise::command(
    slash_command,
    install_context = "Guild|User",
    interaction_context = "Guild|BotDm|PrivateChannel"
)]
pub async fn stealth<'a>(ctx: Context<'a>, stealth: Option<bool>) -> Result<(), BoxedError> {
    let new_stealth = ctx
        .data()
        .write()
        .await
        .users
        .entry(ctx.author().id)
        .and_modify(|user| {
            user.toggle_stealth(stealth);
        })
        .or_insert_with(|| {
            let mut user = UserPrefs::default();
            user.toggle_stealth(stealth);
            user
        })
        .stealth;

    simple_send(
        ctx,
        true,
        false,
        format!(
            "{} You are **{}** now! I guess, I need to consult shinobeatles about that...",
            EMOJI_SETH,
            if new_stealth {
                "stealth"
            } else {
                "not stealth"
            }
        ),
    )
    .await?;

    info!(
        "{} {} ran by {} ({}), result: toggled stealth to {}",
        "COMMAND".blue(),
        "stealth".cyan(),
        ctx.author().name.bright_blue(),
        ctx.author().id.bright_blue(),
        new_stealth
    );

    Ok(())
}

/// Displays your or another user's account creation date
#[poise::command(
    slash_command,
    install_context = "Guild|User",
    interaction_context = "Guild|BotDm|PrivateChannel"
)]
pub async fn age<'a>(
    ctx: Context<'a>,
    #[description = "Selected user"] user: Option<serenity::User>,
) -> Result<(), BoxedError> {
    let u = user.as_ref().unwrap_or_else(|| ctx.author());

    simple_send(
        ctx,
        false,
        true,
        format!(
            "{} <@{}>'s account was created at **{}**, <t:{}:R>.{}",
            EMOJI_SETH_DRAWING,
            u.id,
            u.created_at(),
            u.created_at().timestamp(),
            match DateTime::from(SystemTime::now())
                .years_since(u.created_at().to_utc())
                .unwrap_or(0)
            {
                0 => " Well, this is a newbie.".to_string(),
                1..=3 => " Certified junior, I guess.".to_string(),
                4..=6 => " In their prime!".to_string(),
                7..=9 => " Kinda old one!".to_string(),
                _ => " W... wow, this is an ancient fossil! ".to_string() + EMOJI_SETH_PANIC,
            }
        ),
    )
    .await?;

    info!(
        "{} {} ran by {} ({})",
        "COMMAND".blue(),
        "age".cyan(),
        ctx.author().name.bright_blue(),
        ctx.author().id.bright_blue(),
    );
    Ok(())
}

/// Displays user's avatar
#[poise::command(
    slash_command,
    install_context = "Guild|User",
    interaction_context = "Guild|BotDm|PrivateChannel"
)]
pub async fn avatar<'a>(
    ctx: Context<'a>,
    #[description = "Selected user"] user: Option<serenity::User>,
) -> Result<(), BoxedError> {
    let u = user.as_ref().unwrap_or_else(|| ctx.author());

    simple_send(
        ctx,
        false,
        true,
        format!(
            "{} <@{}>'s avatar: [link]({})",
            EMOJI_SETH_DRAWING,
            u.id,
            u.avatar_url().unwrap_or(u.default_avatar_url())
        ),
    )
    .await?;

    info!(
        "{} {} ran by {} ({})",
        "COMMAND".blue(),
        "avatar".cyan(),
        ctx.author().name.bright_blue(),
        ctx.author().id.bright_blue(),
    );
    Ok(())
}

/// Rolls some dices. Rolls 1d20 by default.
#[poise::command(
    slash_command,
    install_context = "Guild|User",
    interaction_context = "Guild|BotDm|PrivateChannel"
)]
pub async fn dice<'a>(
    ctx: Context<'a>,
    #[description = "Count of dice sides"] sides: Option<usize>,
    #[description = "Count of dices"] dices: Option<usize>,
    #[description = "User to compete with"] opponent: Option<User>,
) -> Result<(), BoxedError> {
    let sides = sides.unwrap_or(20);
    let dices = dices.unwrap_or(1);

    if sides == 0 || dices == 0 {
        simple_send(
            ctx,
            false,
            true,
            format!(
                "{} This 0-dice strategy makes no sense!",
                EMOJI_SETH_SURPRISED
            ),
        )
        .await?;

        info!(
            "{} {} ran by {} ({}), result: caught 0 multiplication.",
            "COMMAND".blue(),
            "dice".cyan(),
            ctx.author().name.bright_blue(),
            ctx.author().id.bright_blue(),
        );

        return Ok(());
    }

    if sides.checked_mul(dices).is_none() {
        simple_send(
            ctx,
            false,
            true,
            format!("{} I.. I don't have that many dices!", EMOJI_SETH_SURPRISED),
        )
        .await?;

        info!(
            "{} {} ran by {} ({}), result: caught integer overflow.",
            "COMMAND".blue(),
            "dice".cyan(),
            ctx.author().name.bright_blue(),
            ctx.author().id.bright_blue(),
        );

        return Ok(());
    }

    fn roll(sides: usize, dices: usize) -> (usize, String) {
        match dices {
            1 => {
                let roll: usize = rand::random_range(1..=sides);
                (roll, format!("threw one d{} - got **{}**.", sides, roll))
            }
            2..=10 => {
                let mut rolls_sum: usize = 0;
                let rolls_record = (1..=dices)
                    .into_iter()
                    .map(|_| {
                        let roll: usize = rand::random_range(1..=sides);
                        rolls_sum += roll;
                        roll.to_string()
                    })
                    // I wish they stabilized Iterator::intersperse_with()
                    .collect::<Vec<String>>()
                    .join(" + ");

                (
                    rolls_sum,
                    format!(
                        "threw {}d{}: {} = **{}**.",
                        dices, sides, rolls_record, rolls_sum
                    ),
                )
            }
            _ => {
                let rolls_sum: usize = rand::random_range(0..=sides * dices);
                (
                    rolls_sum,
                    format!(
                        "threw {}d{} - got **{}**. I'm running out of dices!",
                        dices, sides, rolls_sum
                    ),
                )
            }
        }
    }

    let mut reply = format!("{} ", EMOJI_SETH_GLASSES);
    if let Some(opponent) = opponent {
        reply += "It's time for some tabletop games!\n";

        let (author_roll, athor_roll_string) = roll(sides, dices);
        let (opponent_roll, opponent_roll_string) = roll(sides, dices);
        reply += &format!("<@{}> {}\n", ctx.author().id, athor_roll_string);
        reply += &format!("<@{}> {}\n", opponent.id, opponent_roll_string);

        match author_roll.cmp(&opponent_roll) {
            std::cmp::Ordering::Less => {
                reply += &format!(
                    "\n<@{}> wins with the score **{}**!",
                    opponent.id, opponent_roll
                );
            }
            std::cmp::Ordering::Equal => reply += "***Tie!***",
            std::cmp::Ordering::Greater => {
                reply += &format!(
                    "\n<@{}> wins with the score **{}**!",
                    ctx.author().id,
                    author_roll
                );
            }
        }
    } else {
        reply += &format!("<@{}> {}", ctx.author().id, roll(sides, dices).1);
    }

    simple_send(ctx, false, true, reply).await?;

    info!(
        "{} {} ran by {} ({})",
        "COMMAND".blue(),
        "dice".cyan(),
        ctx.author().name.bright_blue(),
        ctx.author().id.bright_blue(),
    );
    Ok(())
}

/// Checks, whether this message is true or false, based on random, user age and message length. Completely useless.
#[poise::command(
    context_menu_command = "Is this true?",
    install_context = "Guild|User",
    interaction_context = "Guild|BotDm|PrivateChannel"
)]
pub async fn isthistrue<'a>(
    ctx: Context<'a>,
    #[description = "Message to check"] msg: Message,
) -> Result<(), BoxedError> {
    let user_age_years = DateTime::<Utc>::from(SystemTime::now())
        // there could be .years_since(), but we love precision!
        .signed_duration_since(*msg.author.created_at())
        .as_seconds_f64()
        .div(3600.0)
        .div(24.0)
        .div(365.0);
    let user_msg_len_log = f64::ln(msg.content.len() as f64);
    let truth_probability = (user_age_years / 1.5 + user_msg_len_log / 3.0)
        .mul(10.0)
        .clamp(30.0, 70.0)
        .div(100.0);

    let is_true = rand::random_bool(truth_probability);

    if is_true {
        simple_send(ctx, false,false,  format!(
            "{} Yes! My analysis says, that {} is **true** with the probability of ***{:.2}%***{}",
            EMOJI_SETH_GLASSES,
            msg.link(),
            truth_probability * 100.0,
            if truth_probability >= 0.5 {
                "!"
            } else {
                "... W-well, I suppose so!"
            }
        ))
        .await?;
    } else {
        simple_send(
            ctx,
            false,
            false,
            format!(
                "{} No! {} is **false** with the probability of ***{:.2}%***{}",
                EMOJI_SETH_NO,
                msg.link(),
                (1.0 - truth_probability) * 100.0,
                if truth_probability <= 0.5 {
                    "!"
                } else {
                    "... W-well, I suppose so!"
                }
            ),
        )
        .await?;
    }

    info!(
        "{} {} ran by {} ({}), result: {} | {} + {} -> {}",
        "COMMAND".blue(),
        "isthistrue".cyan(),
        ctx.author().name.bright_blue(),
        ctx.author().id.bright_blue(),
        is_true,
        user_age_years,
        user_msg_len_log,
        truth_probability
    );
    Ok(())
}
