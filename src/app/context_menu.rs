//! Right-click action menu for chats and messages.
use super::{App, ChatId, Focus, Mode, TelegramCommand};
use crate::actions::Action;
use yazi_term::event::{KeyCode, KeyEvent, Modifiers};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MenuAction {
    Reply,
    Preview,
    CopyText,
    CopyLink,
    Forward,
    Pin,
    Delete,
    OpenComments,
    ChatInfo,
    ClearMedia,
    ChatPin,
    ChatArchive,
    ChatMute,
    ChatMarkRead,
    ChatClearMedia,
}

#[derive(Clone, Debug)]
pub struct Item {
    pub label: String,
    pub action: MenuAction,
}

#[derive(Clone, Debug)]
pub struct State {
    pub title: String,
    pub items: Vec<Item>,
    pub selected: usize,
    pub x: u16,
    pub y: u16,
    pub target_chat: ChatId,
    pub target_message: Option<i32>,
    pub hit_regions: Vec<(u16, u16, u16, usize)>,
}

impl App {
    pub(super) fn open_message_menu(&mut self, message_id: i32, x: u16, y: u16) {
        let Some(chat_id) = self.active_chat_id else {
            return;
        };
        let Some(message) = self
            .messages
            .get(&chat_id)
            .and_then(|messages| messages.iter().find(|message| message.id == message_id))
            .cloned()
        else {
            return;
        };
        self.focus = Focus::Conversation;
        self.narrow_conversation = true;
        self.mode = Mode::Navigate;
        self.select_message_id(message_id, false);
        let channel = self
            .chats
            .iter()
            .find(|chat| chat.id == chat_id)
            .is_some_and(|chat| chat.kind == crate::model::ChatKind::Channel);
        let mut items = Vec::new();
        if channel {
            items.push(Item {
                label: "打开评论区".to_owned(),
                action: MenuAction::OpenComments,
            });
        }
        if message.attachment.is_some() {
            items.push(Item {
                label: if message
                    .attachment
                    .as_ref()
                    .is_some_and(|attachment| attachment.supports_preview())
                {
                    "预览".to_owned()
                } else {
                    "打开".to_owned()
                },
                action: MenuAction::Preview,
            });
        }
        if !channel && message.id > 0 {
            items.push(Item {
                label: "回复".to_owned(),
                action: MenuAction::Reply,
            });
        }
        if !message.text.is_empty() {
            items.push(Item {
                label: "复制文字".to_owned(),
                action: MenuAction::CopyText,
            });
        }
        if message.id > 0 {
            items.push(Item {
                label: "复制链接".to_owned(),
                action: MenuAction::CopyLink,
            });
            items.push(Item {
                label: "转发".to_owned(),
                action: MenuAction::Forward,
            });
            items.push(Item {
                label: "置顶".to_owned(),
                action: MenuAction::Pin,
            });
            items.push(Item {
                label: "删除".to_owned(),
                action: MenuAction::Delete,
            });
        }
        items.push(Item {
            label: "聊天资料".to_owned(),
            action: MenuAction::ChatInfo,
        });
        items.push(Item {
            label: "清理此聊天的附件".to_owned(),
            action: MenuAction::ClearMedia,
        });
        self.context_menu = Some(State {
            title: "消息操作".to_owned(),
            items,
            selected: 0,
            x,
            y,
            target_chat: chat_id,
            target_message: Some(message_id),
            hit_regions: Vec::new(),
        });
    }

    pub(super) fn open_chat_menu(&mut self, chat_id: ChatId, x: u16, y: u16) {
        let Some(chat) = self.chats.iter().find(|chat| chat.id == chat_id).cloned() else {
            return;
        };
        let now = chrono::Utc::now().timestamp();
        let mut items = vec![Item {
            label: if self.chat_pin_position(chat_id).is_some() {
                "取消置顶".to_owned()
            } else {
                "置顶聊天".to_owned()
            },
            action: MenuAction::ChatPin,
        }];
        items.push(Item {
            label: if chat.membership.archived {
                "取消归档".to_owned()
            } else {
                "归档".to_owned()
            },
            action: MenuAction::ChatArchive,
        });
        items.push(Item {
            label: if chat.membership.mute_until > now {
                "取消静音".to_owned()
            } else {
                "静音".to_owned()
            },
            action: MenuAction::ChatMute,
        });
        if chat.unread > 0 || chat.membership.unread_mark {
            items.push(Item {
                label: "标为已读".to_owned(),
                action: MenuAction::ChatMarkRead,
            });
        }
        items.push(Item {
            label: "清理此聊天的附件".to_owned(),
            action: MenuAction::ChatClearMedia,
        });
        self.context_menu = Some(State {
            title: "聊天操作".to_owned(),
            items,
            selected: 0,
            x,
            y,
            target_chat: chat_id,
            target_message: None,
            hit_regions: Vec::new(),
        });
    }

    pub(super) fn handle_context_menu_key(&mut self, key: &KeyEvent) -> Vec<TelegramCommand> {
        if key.modifiers.contains(Modifiers::CONTROL) && key.code == KeyCode::Char('c') {
            return self.quit();
        }
        match key.code {
            KeyCode::Escape | KeyCode::Char('q') => self.context_menu = None,
            KeyCode::Up | KeyCode::Char('k') => {
                if let Some(menu) = &mut self.context_menu {
                    menu.selected = menu.selected.saturating_sub(1);
                }
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if let Some(menu) = &mut self.context_menu {
                    menu.selected = menu
                        .selected
                        .saturating_add(1)
                        .min(menu.items.len().saturating_sub(1));
                }
            }
            KeyCode::Enter | KeyCode::Char('l') => {
                return self.activate_context_menu();
            }
            _ => {}
        }
        Vec::new()
    }

    pub(super) fn handle_context_menu_mouse(
        &mut self,
        mouse: yazi_term::event::MouseEvent,
    ) -> Vec<TelegramCommand> {
        use yazi_term::event::{MouseButton, MouseEventKind};
        let Some(menu) = &mut self.context_menu else {
            return Vec::new();
        };
        match mouse.kind {
            MouseEventKind::ScrollUp => {
                menu.selected = menu.selected.saturating_sub(1);
            }
            MouseEventKind::ScrollDown => {
                menu.selected = menu
                    .selected
                    .saturating_add(1)
                    .min(menu.items.len().saturating_sub(1));
            }
            MouseEventKind::Down(MouseButton::Left) => {
                let index = menu
                    .hit_regions
                    .iter()
                    .rev()
                    .find(|&&(left, right, row, _)| {
                        row == mouse.row && (left..right).contains(&mouse.column)
                    })
                    .map(|&(_, _, _, index)| index);
                if let Some(index) = index {
                    menu.selected = index;
                    return self.activate_context_menu();
                }
                self.context_menu = None;
            }
            MouseEventKind::Down(MouseButton::Right) => self.context_menu = None,
            _ => {}
        }
        Vec::new()
    }

    fn activate_context_menu(&mut self) -> Vec<TelegramCommand> {
        let Some(menu) = self.context_menu.take() else {
            return Vec::new();
        };
        let Some(item) = menu.items.get(menu.selected).cloned() else {
            return Vec::new();
        };
        let chat_id = menu.target_chat;
        if let Some(message_id) = menu.target_message {
            self.active_chat_id = Some(chat_id);
            self.selected_message = Some(message_id);
            self.selected_action = 0;
            self.focus = Focus::Conversation;
            self.narrow_conversation = true;
            self.mode = Mode::Navigate;
        } else {
            self.focus = Focus::Chats;
            self.mode = Mode::Navigate;
        }
        match item.action {
            MenuAction::Reply => self.run_action(&Action::Reply, 1),
            MenuAction::Preview => self.preview_selected_media(),
            MenuAction::CopyText => self.run_action(&Action::CopyText, 1),
            MenuAction::CopyLink => self.run_action(&Action::CopyLink, 1),
            MenuAction::Forward => self.run_action(&Action::ForwardMessage, 1),
            MenuAction::Pin => self.run_action(&Action::Pin, 1),
            MenuAction::Delete => self.run_action(&Action::DeleteMessage, 1),
            MenuAction::OpenComments => self.open_channel_comments(),
            MenuAction::ChatInfo => {
                self.active_chat_id = Some(chat_id);
                self.run_action(&Action::ChatInfo, 1)
            }
            MenuAction::ClearMedia | MenuAction::ChatClearMedia => self.clear_chat_media(chat_id),
            MenuAction::ChatPin => self.run_action(&Action::Pin, 1),
            MenuAction::ChatArchive => self.run_action(&Action::Archive, 1),
            MenuAction::ChatMute => {
                let muted = self
                    .chats
                    .iter()
                    .find(|chat| chat.id == chat_id)
                    .is_some_and(|chat| {
                        chat.membership.mute_until > chrono::Utc::now().timestamp()
                    });
                self.run_action(
                    if muted {
                        &Action::UnmuteChat
                    } else {
                        &Action::MuteChat
                    },
                    1,
                )
            }
            MenuAction::ChatMarkRead => self.run_action(&Action::MarkRead, 1),
        }
    }
}
