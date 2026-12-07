//! One typed action vocabulary for Lua, help and the application command line.
//!
//! Like Codex's slash commands and which-key descriptions, metadata belongs to
//! the action, not to each presentation of it. No upstream runtime is copied.

macro_rules! actions {
    ($( $variant:ident => ($name:literal, $description:literal) ),+ $(,)?) => {
        #[derive(Clone, Debug, Eq, PartialEq)]
        pub enum Action {
            $( $variant, )+
            Jump(String),
        }
        impl Action {
            #[must_use]
            pub fn parse(value: &str) -> Option<Self> {
                match value {
                    $( $name => Some(Self::$variant), )+
                    _ => value.strip_prefix("jump ")
                        .filter(|alias| !alias.is_empty())
                        .map(|alias| Self::Jump(alias.to_owned())),
                }
            }
            #[must_use]
            pub const fn name(&self) -> &'static str {
                match self { $( Self::$variant => $name, )+ Self::Jump(_) => "jump" }
            }
            #[must_use]
            pub const fn description(&self) -> &'static str {
                match self { $( Self::$variant => $description, )+ Self::Jump(_) => "打开已配置的聊天别名" }
            }
        }
    }
}

actions! {
    Quit => ("quit", "退出 Termgram"),
    ReloadConfig => ("reload_config", "重新加载 Lua 配置"),
    CommandLine => ("command", "浏览并执行应用命令"),
    PasteClipboard => ("paste_clipboard", "把剪贴板里的文件、图片或文字粘贴到草稿"),
    Attach => ("attach", "往当前草稿添加文件"),
    Attachments => ("attachments", "查看草稿里的附件"),
    RemoveAttachment => ("remove_attachment", "移除选中的草稿附件"),
    AttachmentFormat => ("attachment_format", "在“照片”和“原文件”之间切换"),
    CompleteNext => ("complete_next", "补全下一个命令候选"),
    CompletePrevious => ("complete_previous", "补全上一个命令候选"),
    HistoryPrevious => ("history_previous", "调出更早的同前缀命令"),
    HistoryNext => ("history_next", "调出更晚的同前缀命令"),
    Help => ("help", "显示当前生效的快捷键"),
    Settings => ("settings", "打开设置"),
    Accounts => ("accounts", "切换 Telegram 账号"),
    NextAccount => ("next_account", "切换到下一个账号"),
    AddAccount => ("add_account", "添加 Telegram 账号"),
    Open => ("open", "打开选中的项目"),
    Preview => ("preview", "放大选中的图片或贴纸"),
    Compose => ("compose", "写消息或回复选中的消息"),
    ExpandCompose => ("expand_compose", "全屏写消息并预览附件"),
    ForwardMessage => ("forward_message", "选择转发目标"),
    SaveMessage => ("save_message", "转发到收藏夹"),
    SavedMessages => ("saved_messages", "打开收藏夹"),
    CopyText => ("copy_text", "复制消息文字或说明"),
    CopyLink => ("copy_link", "复制消息链接"),
    DeleteMessage => ("delete_message", "选择删除范围并确认删除"),
    EditMessage => ("edit_message", "编辑消息或继续未完成的编辑"),
    DiscardEdit => ("discard_edit", "丢弃这条聊天里未保存的编辑"),
    Send => ("send", "发送当前草稿"),
    Newline => ("newline", "插入换行"),
    Cancel => ("cancel", "取消或返回上一层"),
    Focus => ("focus", "切换焦点面板"),
    Up => ("up", "向上移动"),
    Down => ("down", "向下移动"),
    MessageUp => ("message_up", "选择更早的消息"),
    MessageDown => ("message_down", "选择更新的消息"),
    PageUp => ("page_up", "向上翻一页"),
    PageDown => ("page_down", "向下翻一页"),
    Oldest => ("oldest", "跳到已加载的最早消息"),
    Latest => ("latest", "跳到最新消息"),
    FirstUnread => ("first_unread", "跳到第一条未读"),
    MarkRead => ("mark_read", "把整个聊天标为已读"),
    MarkUnread => ("mark_unread", "把这个聊天标为未读提醒"),
    MuteChat => ("mute_chat", "在 Telegram 上静音这个聊天"),
    UnmuteChat => ("unmute_chat", "恢复这个聊天的通知"),
    Mentions => ("mentions", "查看未读提及和回复"),
    Filter => ("filter", "按标题过滤聊天"),
    Refresh => ("refresh", "刷新聊天和分类"),
    Reply => ("reply", "回复选中的消息"),
    ReplyTarget => ("reply_target", "打开被回复的原消息"),
    OpenLink => ("open_link", "打开选中的链接"),
    OpenComments => ("open_comments", "打开这条频道帖子的评论区"),
    NextAction => ("next_action", "选择下一个消息操作"),
    PreviousAction => ("previous_action", "选择上一个消息操作"),
    Reactions => ("reactions", "选择表情回应"),
    ClearReactions => ("clear_reactions", "移除自己在这条消息上的回应"),
    Stickers => ("stickers", "打开贴纸面板"),
    StickerSetNext => ("sticker_set_next", "显示下一个贴纸包"),
    StickerSetPrevious => ("sticker_set_previous", "显示上一个贴纸包"),
    Poll => ("poll", "查看投票并检查自己的选择"),
    TogglePollAnswer => ("toggle_poll_answer", "选中或取消这个选项"),
    RetractVote => ("retract_vote", "准备撤回投票"),
    Spoilers => ("spoilers", "显示或隐藏剧透"),
    ExpandQuote => ("expand_quote", "展开或收起引用"),
    Reveal => ("reveal", "在访达中显示选中的文件"),
    Redraw => ("redraw", "重绘终端"),
    Home => ("home", "移到输入框开头"),
    End => ("end", "移到输入框末尾"),
    Left => ("left", "向左移动"),
    Right => ("right", "向右移动"),
    Backspace => ("backspace", "删除前一个字符"),
    Delete => ("delete", "删除后一个字符"),
    Clear => ("clear", "清空输入框"),
    DeleteWord => ("delete_word", "删除前一个词"),
    Noop => ("noop", "取消这个按键绑定"),
    ChatColor => ("chat_color", "选择聊天颜色"),
    FolderColor => ("folder_color", "选择分类颜色"),
    Search => ("search", "用正则搜索本机缓存的消息"),
    SearchScope => ("search_scope", "切换搜索范围"),
    SearchMore => ("search_more", "显示下一页搜索结果"),
    SearchPrevious => ("search_previous", "显示上一页搜索结果"),
    SearchQuery => ("search_query", "编辑搜索关键词"),
    ChatInfo => ("chat_info", "显示聊天和分类编号"),
    FolderNext => ("folder_next", "切换到下一个分类"),
    FolderPrevious => ("folder_previous", "切换到上一个分类"),
    ViewAll => ("view_all", "只看全部聊天"),
    ViewUnread => ("view_unread", "只看未读聊天"),
    ViewDirect => ("view_direct", "只看私聊"),
    ViewGroups => ("view_groups", "只看群组"),
    ViewChannels => ("view_channels", "只看频道"),
    Pin => ("pin", "修改选中的 Telegram 置顶"),
    PinUp => ("pin_up", "把置顶聊天上移"),
    PinDown => ("pin_down", "把置顶聊天下移"),
    Archive => ("archive", "修改聊天归档状态"),
    Pins => ("pins", "浏览置顶消息"),
    PinsMore => ("pins_more", "显示下一页置顶消息"),
    PinsPrevious => ("pins_previous", "显示上一页置顶消息"),
    UnpinAll => ("unpin_all", "确认后取消全部置顶"),
    ToggleSidebar => ("toggle_sidebar", "显示或隐藏聊天列表"),
}
