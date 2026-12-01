use super::{Editor, MessageKind};

impl Editor {
    pub(super) fn set_info(&mut self, msg: impl Into<String>) {
        self.status_message = msg.into();
        self.status_kind = MessageKind::Info;
    }

    pub(super) fn set_error(&mut self, msg: impl Into<String>) {
        self.status_message = msg.into();
        self.status_kind = MessageKind::Error;
    }

    pub(super) fn set_prompt(&mut self, msg: impl Into<String>) {
        self.status_message = msg.into();
        self.status_kind = MessageKind::Prompt;
    }
}
