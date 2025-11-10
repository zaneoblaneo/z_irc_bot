#![allow(dead_code, unused_variables)]
use irc::client::prelude::*;
use futures_util::StreamExt;
use std::{ collections::HashMap, fmt::Display };


#[derive(Debug)]
enum Error {
    IrcError(irc::error::Error),
}

impl Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        writeln!(f, "{:#?}", self)
    }
}

impl From<irc::error::Error> for Error {
    fn from(o: irc::error::Error) -> Self {
        Self::IrcError(o)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PermLevel {
    User,
    Vip,
    Mod,
    Admin,
    Owner,
}

/// Virt functions are not yet supported.
///
/// Native functions must have a signature defined as such:
/// fn([user that sent the message that matched], 
///    [The permission level of that user],
///    [A ' ' seperated list of all words in the message that matched])
/// -> [The message to return to the user]
enum CommandType {
    Virt(String),
    Native(fn(user: String, perm_level: PermLevel, args: Vec<String>) -> String),
}


fn ping(_user: String, perm_level: PermLevel, _args: Vec<String>) -> String {
    if perm_level == PermLevel::User {
        return "".to_owned();
    }
    "Pong!".to_owned()
}

fn cmd_z_irc_bot(user: String, _perm_level: PermLevel, args: Vec<String>) -> String {
    let user_to_be_pinged: String = if args.len() == 0 {
        user.clone()
    } else {
        let mut out_buf = String::new();
        if !args[0].starts_with('@') {
            out_buf += "@";
        }
        out_buf += &args[0];
        out_buf
    };

    format!("{user_to_be_pinged}, I am a bot. You can find my code over at https://github.com/zaneoblaneo/z_irc_bot")
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    let config = Config::load("./irc_config.toml")?;
    let mut client = Client::from_config(config.clone()).await?;
    client.identify()?;
    if let Some(pass) = &config.nick_password {
        client.send_privmsg("NickServ", format!("IDENTIFY {}", pass))?;
    };
    let mut stream = client.stream()?;
    // const GLOBAL_OPS_LIST: [&'static str; 1] = ["freenode/user/Zaneoblaneo"];

    let mut users: HashMap<String, PermLevel> = HashMap::new();
    users.insert("freenode/user/Zaneoblaneo".to_owned(), PermLevel::Owner);

    let mut commands: HashMap<String, CommandType> = HashMap::new();
    commands.insert("!ping".to_owned(), CommandType::Native(ping));
    
    while let Some(message) = stream.next().await.transpose()? {
        let perm_level: PermLevel;
        let user: String;
        if let Some(prefix) = message.prefix {
            if let Prefix::Nickname(_nick, _user, host) = prefix {
                user = host;
                perm_level = *users.get(&user).unwrap_or(&PermLevel::User);
            } else {
                user = "".to_owned();
                perm_level = PermLevel::User;
            };
        } else {
            user = "".to_owned();
            perm_level = PermLevel::User;
        };
        if let Command::PRIVMSG(channel, message_text) = message.command {
            for (command, command_type) in commands.iter() {
                match command_type {
                    CommandType::Virt(_) => { unreachable!("Virt commands are not yet implemented.") },
                    CommandType::Native(func) => {
                        let to_send_vec: Vec<String> = message_text.clone().split(' ').map(|x| { x.to_owned() }).collect();
                        if to_send_vec.get(0) != Some(command) {
                            continue;
                        }
                        let to_send = func(user.clone(), perm_level, to_send_vec);
                        client.send_privmsg(&channel, to_send)?;
                    },
                }
            }
        }
    }
    Ok(())
}
