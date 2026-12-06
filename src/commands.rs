//! Finite application commands, with explicit aliases and argument contracts.
//! This is an adapter to actions, not an Ex or shell interpreter.

use crate::actions::Action;

#[derive(Clone, Debug)]
pub enum Kind {
    Action(Action),
    Help,
    Chat,
    Open,
    Join,
    Info,
    Config,
    Folder,
    Account,
    Search,
    Pin(bool),
    Archive(bool),
    Sidebar,
    Color,
    Status,
    Attach,
    Paste,
    Read(bool),
    Copy,
    Forward,
    Mute(bool),
    Mentions,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Target {
    None,
    Chat,
    Conversation,
    Message,
    Attachment,
    Preview,
}

pub struct Spec {
    pub name: &'static str,
    pub alias: Option<&'static str>,
    pub arguments: &'static str,
    pub kind: Kind,
    pub target: Target,
    description: &'static str,
}

impl Spec {
    #[must_use]
    pub fn description(&self) -> &str {
        if let Kind::Action(action) = &self.kind {
            action.description()
        } else {
            self.description
        }
    }

    #[must_use]
    pub fn usage(&self) -> String {
        format!(
            "{}{}{}",
            self.name,
            if self.arguments.is_empty() { "" } else { " " },
            self.arguments
        )
    }

    #[must_use]
    pub fn action(&self) -> Option<Action> {
        match &self.kind {
            Kind::Action(action) => Some(action.clone()),
            Kind::Chat | Kind::Open | Kind::Join | Kind::Info | Kind::Status => None,
            Kind::Config => Some(Action::ReloadConfig),
            Kind::Help => Some(Action::CommandLine),
            Kind::Folder => Some(Action::FolderNext),
            Kind::Account => Some(Action::Accounts),
            Kind::Search => Some(Action::Search),
            Kind::Pin(_) => Some(Action::Pin),
            Kind::Archive(_) => Some(Action::Archive),
            Kind::Sidebar => Some(Action::ToggleSidebar),
            Kind::Color => Some(Action::ChatColor),
            Kind::Attach => Some(Action::Attach),
            Kind::Paste => Some(Action::PasteClipboard),
            Kind::Forward => Some(Action::ForwardMessage),
            Kind::Copy => Some(Action::CopyText),
            Kind::Read(true) => Some(Action::MarkUnread),
            Kind::Read(false) => Some(Action::MarkRead),
            Kind::Mute(true) => Some(Action::MuteChat),
            Kind::Mute(false) => Some(Action::UnmuteChat),
            Kind::Mentions => Some(Action::Mentions),
        }
    }
}

macro_rules! command {
    ($name:literal, $alias:expr, $arguments:literal, $kind:expr, $target:ident, $description:literal) => {
        Spec {
            name: $name,
            alias: $alias,
            arguments: $arguments,
            kind: $kind,
            target: Target::$target,
            description: $description,
        }
    };
}

pub static COMMANDS: &[Spec] = &[
    command!(
        "config",
        None,
        "reload",
        Kind::Config,
        None,
        "校验并重新加载 Lua 配置；出错时保留原配置"
    ),
    command!(
        "reload",
        None,
        "",
        Kind::Action(Action::ReloadConfig),
        None,
        ""
    ),
    command!(
        "info",
        None,
        "",
        Kind::Info,
        Chat,
        "查看聊天详情、权限和慢速模式"
    ),
    command!(
        "join",
        None,
        "<invite link>",
        Kind::Join,
        None,
        "加入前预览邀请，或申请加入"
    ),
    command!(
        "react",
        None,
        "",
        Kind::Action(Action::Reactions),
        Message,
        ""
    ),
    command!("poll", None, "", Kind::Action(Action::Poll), Message, ""),
    command!(
        "spoiler",
        None,
        "",
        Kind::Action(Action::Spoilers),
        Message,
        ""
    ),
    command!(
        "quote",
        None,
        "",
        Kind::Action(Action::ExpandQuote),
        Message,
        ""
    ),
    command!(
        "forward",
        None,
        "<chat or saved>",
        Kind::Forward,
        Message,
        "预览并转发选中的消息"
    ),
    command!(
        "save",
        None,
        "",
        Kind::Action(Action::SaveMessage),
        Message,
        ""
    ),
    command!(
        "saved",
        None,
        "",
        Kind::Action(Action::SavedMessages),
        None,
        ""
    ),
    command!(
        "copy",
        None,
        "[text, link]",
        Kind::Copy,
        Message,
        "复制消息文字或消息链接"
    ),
    command!(
        "delete",
        None,
        "",
        Kind::Action(Action::DeleteMessage),
        Message,
        ""
    ),
    command!(
        "edit",
        None,
        "",
        Kind::Action(Action::EditMessage),
        Conversation,
        ""
    ),
    command!(
        "edit-discard",
        None,
        "",
        Kind::Action(Action::DiscardEdit),
        Conversation,
        ""
    ),
    command!(
        "unread",
        None,
        "",
        Kind::Action(Action::FirstUnread),
        Conversation,
        ""
    ),
    command!(
        "read",
        None,
        "",
        Kind::Read(false),
        Chat,
        "把整个聊天标为已读"
    ),
    command!(
        "mark-unread",
        None,
        "",
        Kind::Read(true),
        Chat,
        "把这个聊天标为未读提醒"
    ),
    command!(
        "paste",
        None,
        "",
        Kind::Paste,
        Chat,
        "把剪贴板里的文件、图片或文字粘贴到草稿"
    ),
    command!(
        "attach",
        None,
        "<paths...>",
        Kind::Attach,
        Chat,
        "把文件加入草稿但不发送"
    ),
    command!(
        "attachments",
        None,
        "",
        Kind::Action(Action::Attachments),
        Conversation,
        ""
    ),
    command!(
        "help",
        Some("h"),
        "[command]",
        Kind::Help,
        None,
        "浏览命令、用法和可用性"
    ),
    command!(
        "chat",
        None,
        "<alias, ID or title>",
        Kind::Chat,
        None,
        "打开本账号已缓存的聊天"
    ),
    command!(
        "open",
        None,
        "<@username or Telegram link>",
        Kind::Open,
        None,
        "查找并打开 Telegram 用户或群组"
    ),
    command!(
        "folder",
        None,
        "<ID or name>",
        Kind::Folder,
        None,
        "切换分类（包括归档）"
    ),
    command!(
        "account",
        None,
        "[slot]",
        Kind::Account,
        None,
        "选择或切换 Telegram 账号"
    ),
    command!(
        "search",
        None,
        "[regex | --cloud [--from me|@name|ID] [--after DATE] [--before DATE] [--media TYPE] [text]]",
        Kind::Search,
        None,
        "本机正则搜索，或按发送者/日期/媒体类型云端搜索"
    ),
    command!(
        "mentions",
        None,
        "",
        Kind::Mentions,
        Chat,
        "查看这个聊天里未读的提及和回复"
    ),
    command!(
        "mute",
        None,
        "[1h|8h|2d|forever]",
        Kind::Mute(true),
        Chat,
        "在 Telegram 上静音这个聊天；默认永久"
    ),
    command!(
        "unmute",
        None,
        "",
        Kind::Mute(false),
        Chat,
        "恢复这个聊天的通知"
    ),
    command!(
        "latest",
        None,
        "",
        Kind::Action(Action::Latest),
        Conversation,
        ""
    ),
    command!("reply", None, "", Kind::Action(Action::Reply), Message, ""),
    command!(
        "preview",
        None,
        "",
        Kind::Action(Action::Preview),
        Preview,
        ""
    ),
    command!(
        "reveal",
        None,
        "",
        Kind::Action(Action::Reveal),
        Attachment,
        ""
    ),
    command!(
        "pins",
        None,
        "",
        Kind::Action(Action::Pins),
        Conversation,
        ""
    ),
    command!(
        "pin",
        None,
        "<chat or message>",
        Kind::Pin(true),
        Chat,
        "置顶指定对象"
    ),
    command!(
        "unpin",
        None,
        "<chat or message>",
        Kind::Pin(false),
        Chat,
        "取消置顶指定对象"
    ),
    command!(
        "archive",
        None,
        "",
        Kind::Archive(true),
        Chat,
        "把这个聊天移到归档"
    ),
    command!(
        "unarchive",
        None,
        "",
        Kind::Archive(false),
        Chat,
        "把这个聊天移出归档"
    ),
    command!(
        "sidebar",
        None,
        "[show, hide or toggle]",
        Kind::Sidebar,
        None,
        "显示或隐藏聊天列表"
    ),
    command!(
        "color",
        None,
        "<chat or folder>",
        Kind::Color,
        None,
        "选择对象的颜色"
    ),
    command!(
        "settings",
        None,
        "",
        Kind::Action(Action::Settings),
        None,
        ""
    ),
    command!(
        "status",
        None,
        "",
        Kind::Status,
        None,
        "查看账号、连接、数据中心和同步状态"
    ),
    command!("refresh", None, "", Kind::Action(Action::Refresh), None, ""),
    command!("quit", Some("q"), "", Kind::Action(Action::Quit), None, ""),
];

#[must_use]
pub fn find(name: &str) -> Option<&'static Spec> {
    COMMANDS
        .iter()
        .find(|spec| spec.name == name || spec.alias == Some(name))
}

/// Only the first whitespace separates a name from its raw argument. In
/// particular, regex backslashes and trailing spaces are never shell-decoded.
#[must_use]
pub fn split(input: &str) -> (&str, Option<&str>) {
    let input = input.trim_start();
    input
        .char_indices()
        .find(|(_, character)| character.is_whitespace())
        .map_or((input, None), |(end, separator)| {
            (&input[..end], Some(&input[end + separator.len_utf8()..]))
        })
}
