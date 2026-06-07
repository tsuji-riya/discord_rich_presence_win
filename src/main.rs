mod discord;
mod windows;

use std::sync::mpsc::{channel};
use std::thread::{sleep, spawn};
use std::time::Duration;
use discord_rich_presence::{DiscordIpc};
use discord_rich_presence::activity::{Activity};
use crate::discord::{new_activity_from_window_info, run_activity};
use crate::windows::get_active_window;

const UPDATE_INTERVAL: Duration = Duration::from_secs(5);

struct ActiveWindowInfo {
    title: String,
    class_name: String,
}

fn main() -> anyhow::Result<()> {
    #[cfg(not(windows))]
    {
        eprintln!("discord_rich_presence is only supported on Windows!");
        exit(1);
    }


    let (activity_update_sender, activity_update_receiver) = channel::<Activity>();

    spawn(move || {
        let mut current_title = String::new();
        loop {
            if let Some(info) = get_active_window() {
                if info.title != current_title {
                    activity_update_sender.send(new_activity_from_window_info(&info));
                    current_title = info.title;
                    println!("Updated title: {}", current_title);
                }
            }
            sleep(UPDATE_INTERVAL);
        }
    });

    run_activity(activity_update_receiver)?;
    Ok(())
}


