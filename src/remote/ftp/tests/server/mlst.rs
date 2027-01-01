//! Purpose: the `MLST` replies of the FTP fixture: `/folder` is a directory.

use super::Peer;

impl Peer {
    pub(super) fn other(&mut self, command: &str, argument: &str) {
        if command == "MLST" && argument == "/locked" {
            self.reply("530 not logged in");
        } else if command == "MLST" && !self.legacy {
            self.facts(argument);
        } else {
            self.reply("502 unsupported");
        }
    }

    fn facts(&mut self, name: &str) {
        let facts = if name == "/folder" {
            "type=dir".to_owned()
        } else if let Some(bytes) = self.files.get(name) {
            format!("type=file;size={};unix.mode=0644", bytes.len())
        } else {
            return self.reply("550 no such file");
        };
        self.reply(&format!("250-facts\r\n {facts}; {name}\r\n250 end"));
    }
}
