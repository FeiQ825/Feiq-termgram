//! Native Telegram dialog filters, independent of SDK and terminal types.

use crate::model::{Chat, ChatId, ChatKind};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(default)]
#[allow(clippy::struct_excessive_bools)]
pub struct ChatMembership {
    pub contact: bool,
    pub bot: bool,
    pub archived: bool,
    pub unread_mark: bool,
    pub mentions: bool,
    pub mute_until: i64,
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(default)]
#[allow(clippy::struct_excessive_bools)]
pub struct Folder {
    pub id: i32,
    pub title: String,
    pub pinned: Vec<ChatId>,
    pub include: Vec<ChatId>,
    pub exclude: Vec<ChatId>,
    pub contacts: bool,
    pub non_contacts: bool,
    pub bots: bool,
    pub groups: bool,
    pub broadcasts: bool,
    pub exclude_muted: bool,
    pub exclude_read: bool,
    pub exclude_archived: bool,
}

impl Folder {
    /// Synthetic identifiers for the built-in views. Telegram filter IDs are
    /// non-negative, so these can never collide with a server-side folder.
    pub const UNREAD_ID: i32 = -1;
    pub const DIRECT_ID: i32 = -2;
    pub const GROUPS_ID: i32 = -3;
    pub const CHANNELS_ID: i32 = -4;

    #[must_use]
    pub fn all() -> Self {
        Self {
            title: "全部聊天".to_owned(),
            ..Self::default()
        }
    }

    #[must_use]
    pub fn archive() -> Self {
        Self {
            id: 1,
            title: "归档".to_owned(),
            ..Self::default()
        }
    }

    fn builtin(id: i32, title: &str) -> Self {
        Self {
            id,
            title: title.to_owned(),
            ..Self::default()
        }
    }

    /// The built-in views shown before the user's own Telegram folders.
    #[must_use]
    pub fn builtin_views() -> Vec<Self> {
        vec![
            Self::all(),
            Self::builtin(Self::UNREAD_ID, "未读"),
            Self::builtin(Self::DIRECT_ID, "私聊"),
            Self::builtin(Self::GROUPS_ID, "群组"),
            Self::builtin(Self::CHANNELS_ID, "频道"),
        ]
    }

    /// Replace the server folder list with one that starts with the built-in
    /// views. All chats stays first, Archive stays last, and user folders keep
    /// their relative order in between.
    #[must_use]
    pub fn with_builtin_views(folders: Vec<Self>) -> Vec<Self> {
        let mut all = folders
            .iter()
            .find(|folder| folder.id == 0)
            .cloned()
            .unwrap_or_else(Self::all);
        all.title = "全部聊天".to_owned();
        let archive = folders
            .iter()
            .find(|folder| folder.id == 1)
            .cloned()
            .unwrap_or_else(Self::archive);
        let mut result = Self::builtin_views();
        result[0] = all;
        result.extend(
            folders
                .into_iter()
                .filter(|folder| folder.id != 0 && folder.id != 1),
        );
        result.push(archive);
        result
    }

    #[must_use]
    pub fn contains(&self, chat: &Chat, now: i64) -> bool {
        match self.id {
            0 => return !chat.membership.archived,
            1 => return chat.membership.archived,
            Self::UNREAD_ID => {
                return !chat.membership.archived
                    && (chat.unread > 0 || chat.membership.unread_mark);
            }
            Self::DIRECT_ID => {
                return !chat.membership.archived && chat.kind == ChatKind::Direct;
            }
            Self::GROUPS_ID => {
                return !chat.membership.archived && chat.kind == ChatKind::Group;
            }
            Self::CHANNELS_ID => {
                return !chat.membership.archived && chat.kind == ChatKind::Channel;
            }
            _ => {}
        }
        if self.exclude.contains(&chat.id) {
            return false;
        }
        if self.include.contains(&chat.id) || self.pinned.contains(&chat.id) {
            return true;
        }
        let membership = &chat.membership;
        let kind = match chat.kind {
            ChatKind::Direct if membership.bot => self.bots,
            ChatKind::Direct if membership.contact => self.contacts,
            ChatKind::Direct => self.non_contacts,
            ChatKind::Group => self.groups,
            ChatKind::Channel => self.broadcasts,
        };
        kind && (!self.exclude_archived || !membership.archived)
            && (!self.exclude_read
                || chat.unread > 0
                || membership.mentions
                || membership.unread_mark)
            && (!self.exclude_muted
                || membership.mute_until <= now
                || (membership.mentions && !membership.archived))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn explicit_membership_wins_and_muted_mentions_follow_desktop_rules() {
        let mut chat = Chat {
            id: 1,
            title: String::new(),
            kind: ChatKind::Group,
            unread: 0,
            last_message_id: None,
            last_message: String::new(),
            last_activity: None,
            read_inbox_max_id: Some(0),
            membership: ChatMembership {
                mute_until: 500,
                ..ChatMembership::default()
            },
        };
        let mut folder = Folder {
            id: 2,
            groups: true,
            exclude_muted: true,
            exclude_read: true,
            ..Folder::default()
        };
        assert!(!folder.contains(&chat, 100));
        chat.membership.mentions = true;
        assert!(folder.contains(&chat, 100));
        chat.membership.archived = true;
        assert!(!folder.contains(&chat, 100));
        folder.include.push(1);
        assert!(folder.contains(&chat, 100));
        folder.exclude.push(1);
        assert!(!folder.contains(&chat, 100));
        folder.exclude.clear();
        folder.include.clear();
        folder.exclude_read = false;
        assert!(folder.contains(&chat, 600));
        folder.exclude_archived = true;
        assert!(!folder.contains(&chat, 600));
        chat.kind = ChatKind::Direct;
        chat.membership.bot = true;
        chat.membership.contact = true;
        folder.contacts = true;
        folder.exclude_archived = false;
        assert!(!folder.contains(&chat, 600));
        folder.bots = true;
        assert!(folder.contains(&chat, 600));
    }

    fn chat(id: ChatId, kind: ChatKind, unread: u32, archived: bool) -> Chat {
        Chat {
            id,
            title: String::new(),
            kind,
            unread,
            last_message_id: None,
            last_message: String::new(),
            last_activity: None,
            read_inbox_max_id: Some(0),
            membership: ChatMembership {
                archived,
                ..ChatMembership::default()
            },
        }
    }

    #[test]
    fn builtin_views_split_directs_groups_channels_and_unread() {
        let now = 0;
        let direct = chat(1, ChatKind::Direct, 0, false);
        let group = chat(2, ChatKind::Group, 0, false);
        let channel = chat(3, ChatKind::Channel, 0, false);
        let unread = chat(4, ChatKind::Group, 5, false);
        let archived = chat(5, ChatKind::Channel, 3, true);
        let views = Folder::builtin_views();
        let view = |id| views.iter().find(|folder| folder.id == id).unwrap();

        assert!(view(Folder::DIRECT_ID).contains(&direct, now));
        assert!(!view(Folder::DIRECT_ID).contains(&group, now));
        assert!(view(Folder::GROUPS_ID).contains(&group, now));
        assert!(!view(Folder::GROUPS_ID).contains(&channel, now));
        assert!(view(Folder::CHANNELS_ID).contains(&channel, now));
        assert!(!view(Folder::CHANNELS_ID).contains(&direct, now));
        assert!(view(Folder::UNREAD_ID).contains(&unread, now));
        assert!(!view(Folder::UNREAD_ID).contains(&direct, now));
        // Archived chats stay out of every built-in category except Archive.
        assert!(!view(Folder::CHANNELS_ID).contains(&archived, now));
        assert!(!view(Folder::UNREAD_ID).contains(&archived, now));
        assert!(Folder::archive().contains(&archived, now));
    }

    #[test]
    fn builtin_views_keep_all_first_archive_last_and_user_folders_between() {
        let server = vec![
            Folder::all(),
            Folder {
                id: 7,
                title: "Work".to_owned(),
                ..Folder::default()
            },
            Folder::archive(),
        ];
        let views = Folder::with_builtin_views(server);
        let ids: Vec<i32> = views.iter().map(|folder| folder.id).collect();
        assert_eq!(
            ids,
            vec![
                0,
                Folder::UNREAD_ID,
                Folder::DIRECT_ID,
                Folder::GROUPS_ID,
                Folder::CHANNELS_ID,
                7,
                1
            ]
        );
        assert_eq!(views[0].title, "全部聊天");
        assert_eq!(views[5].title, "Work");
        assert_eq!(views[6].title, "归档");
    }
}
