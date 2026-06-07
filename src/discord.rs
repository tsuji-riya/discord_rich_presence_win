use std::sync::mpsc::Receiver;
use discord_rich_presence::activity::{Activity, ActivityType, Button, Party};
use discord_rich_presence::{activity, DiscordIpc, DiscordIpcClient};
use crate::ActiveWindowInfo;

pub fn run_activity(activity_update_receiver: Receiver<Activity>) -> anyhow::Result<()> {
    let mut client = DiscordIpcClient::new("1513085672884404234");
    client.connect()?;

    loop {
        client.set_activity(activity_update_receiver.recv()?)?;
        println!("Updated activity");
    }
}

pub fn new_activity_from_window_info(window_info: &ActiveWindowInfo) -> Activity<'static> {
    Activity::new()
        .name(window_info.title.clone())
        .details(window_info.title.clone())
        .details_url("https://github.com/tsuji-riya/discord_rich_presence_win/")
        .state(window_info.class_name.clone())
        .state_url("https://github.com/tsuji-riya/discord_rich_presence_win/")
        .activity_type(ActivityType::Competing)
}